//! Family trees (J-01 wave contract, plan #60, Trees and permissions; FT-004, FT-081):
//! `POST /v1/trees`, `GET /v1/trees` and `GET /v1/trees/{tree_id}`.
//!
//! A new tree is private and requires approval of changes by default (FR-002), is owned by its
//! creator, and starts with the creator as its first person. Fictional trees carry a flag
//! (FT-081).

use std::collections::BTreeMap;

use axum::{
    Json,
    extract::{Path, State},
    http::StatusCode,
};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;
use uuid::Uuid;

use crate::{
    auth::Auth,
    error::{ApiError, ErrorBody},
    graph::{self, GraphOp},
    json::ApiJson,
    permissions::{self, Role},
    state::AppState,
};

/// Longest tree name, in characters.
pub const MAX_TREE_NAME_LENGTH: usize = 100;

#[derive(Debug, Deserialize, ToSchema)]
pub struct CreateTreeRequest {
    #[schema(example = "The Lovelace family")]
    pub name: String,
    /// A tree of invented people (a story or a game), kept apart from real families. Default
    /// false.
    #[serde(default)]
    pub fictional: bool,
}

/// Who can see a tree. Only `private` exists in M1.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Visibility {
    Private,
}

/// A tree, as its members see it.
#[derive(Debug, Clone, Serialize, ToSchema)]
pub struct Tree {
    /// UUIDv7.
    #[schema(value_type = String, example = "01939d6e-7f3a-7c2b-9d4e-5f6a7b8c9d0e")]
    pub id: Uuid,
    pub name: String,
    pub visibility: Visibility,
    /// Whether changes by non-owners need the owner's approval. Owners' own changes never do.
    pub requires_approval: bool,
    pub fictional: bool,
    /// The caller's role in this tree.
    pub role: Role,
    /// The person the tree opens on: its creator.
    #[schema(value_type = String)]
    pub root_person_id: Uuid,
}

#[derive(Debug, Serialize, ToSchema)]
pub struct TreeList {
    pub trees: Vec<Tree>,
}

/// A row of `trees` joined with the caller's membership.
#[derive(sqlx::FromRow)]
struct TreeRow {
    id: Uuid,
    name: String,
    visibility: String,
    requires_approval: bool,
    fictional: bool,
    role: String,
    root_person_id: Uuid,
}

impl TreeRow {
    fn into_tree(self) -> Result<Tree, ApiError> {
        let visibility = match self.visibility.as_str() {
            "private" => Visibility::Private,
            other => return Err(ApiError::internal_from("unknown tree visibility", other)),
        };
        let role = Role::parse(&self.role)
            .ok_or_else(|| ApiError::internal_from("unknown tree role", &self.role))?;
        Ok(Tree {
            id: self.id,
            name: self.name,
            visibility,
            requires_approval: self.requires_approval,
            fictional: self.fictional,
            role,
            root_person_id: self.root_person_id,
        })
    }
}

/// Creates a tree owned by the caller, with the caller as its first person.
#[utoipa::path(
    post,
    path = "/v1/trees",
    tag = "trees",
    request_body = CreateTreeRequest,
    responses(
        (status = 201, description = "Tree created: private, requires approval, owned by the caller, opening on the caller's person", body = Tree),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 403, description = "`csrf_required`: a cookie session without `X-CSRF: 1`", body = ErrorBody),
        (status = 422, description = "`validation_failed`, with `fields`", body = ErrorBody),
    ),
    security(("session_cookie" = []), ("bearer" = []))
)]
pub async fn create_tree(
    State(state): State<AppState>,
    auth: Auth,
    ApiJson(req): ApiJson<CreateTreeRequest>,
) -> Result<(StatusCode, Json<Tree>), ApiError> {
    let name = req.name.trim().to_string();
    let length = name.chars().count();
    let problem = if length == 0 || length > MAX_TREE_NAME_LENGTH {
        Some(format!(
            "Enter a name of 1 to {MAX_TREE_NAME_LENGTH} characters."
        ))
    } else if name.contains('\0') {
        // PostgreSQL text can't store it.
        Some("Remove the unsupported character from the name.".into())
    } else {
        None
    };
    if let Some(problem) = problem {
        return Err(ApiError::validation(BTreeMap::from([(
            "name".into(),
            problem,
        )])));
    }

    let tree_id = Uuid::now_v7();
    let person_id = Uuid::now_v7();
    let account = &auth.account;

    let mut tx = state
        .pg
        .begin()
        .await
        .map_err(|e| ApiError::internal_from("could not start a transaction", e))?;
    sqlx::query(
        "INSERT INTO trees (id, name, fictional, created_by, root_person_id)
         VALUES ($1, $2, $3, $4, $5)",
    )
    .bind(tree_id)
    .bind(&name)
    .bind(req.fictional)
    .bind(account.id)
    .bind(person_id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::internal_from("could not create a tree", e))?;
    sqlx::query(
        "INSERT INTO tree_memberships (tree_id, account_id, role) VALUES ($1, $2, 'owner')",
    )
    .bind(tree_id)
    .bind(account.id)
    .execute(&mut *tx)
    .await
    .map_err(|e| ApiError::internal_from("could not add the tree's owner", e))?;
    let outbox_id = graph::enqueue(
        &mut tx,
        tree_id,
        Some(account.id),
        vec![
            GraphOp::CreateTree {
                tree_id,
                name: name.clone(),
            },
            GraphOp::CreatePerson {
                person_id,
                tree_id,
                kind: "human".into(),
                given_name: account.display_name.clone(),
                family_name: None,
                account_id: Some(account.id),
            },
        ],
    )
    .await?;
    tx.commit()
        .await
        .map_err(|e| ApiError::internal_from("could not save a tree", e))?;

    // The tree exists once PostgreSQL has it; the graph follows now or from the worker.
    graph::apply_now(&state, tree_id, outbox_id).await;

    Ok((
        StatusCode::CREATED,
        Json(Tree {
            id: tree_id,
            name,
            visibility: Visibility::Private,
            requires_approval: true,
            fictional: req.fictional,
            role: Role::Owner,
            root_person_id: person_id,
        }),
    ))
}

/// The trees the caller belongs to, with their role in each, newest first.
#[utoipa::path(
    get,
    path = "/v1/trees",
    tag = "trees",
    responses(
        (status = 200, description = "The caller's trees", body = TreeList),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
    ),
    security(("session_cookie" = []), ("bearer" = []))
)]
pub async fn list_trees(
    State(state): State<AppState>,
    auth: Auth,
) -> Result<Json<TreeList>, ApiError> {
    let rows = sqlx::query_as::<_, TreeRow>(
        "SELECT t.id, t.name, t.visibility, t.requires_approval, t.fictional, m.role, t.root_person_id
         FROM trees t JOIN tree_memberships m ON m.tree_id = t.id
         WHERE m.account_id = $1
         ORDER BY t.id DESC",
    )
    .bind(auth.account.id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| ApiError::internal_from("could not list trees", e))?;
    let trees = rows
        .into_iter()
        .map(TreeRow::into_tree)
        .collect::<Result<_, _>>()?;
    Ok(Json(TreeList { trees }))
}

/// One tree the caller belongs to.
#[utoipa::path(
    get,
    path = "/v1/trees/{tree_id}",
    tag = "trees",
    params(("tree_id" = String, Path, description = "The tree's id")),
    responses(
        (status = 200, description = "The tree", body = Tree),
        (status = 401, description = "`unauthenticated`", body = ErrorBody),
        (status = 404, description = "`not_found`: no such tree, or the caller isn't a member", body = ErrorBody),
    ),
    security(("session_cookie" = []), ("bearer" = []))
)]
pub async fn get_tree(
    State(state): State<AppState>,
    auth: Auth,
    Path(tree_id): Path<String>,
) -> Result<Json<Tree>, ApiError> {
    let tree_id = permissions::parse_tree_id(&tree_id)?;
    permissions::require_view(&state.pg, auth.account.id, tree_id).await?;
    let row = sqlx::query_as::<_, TreeRow>(
        "SELECT t.id, t.name, t.visibility, t.requires_approval, t.fictional, m.role, t.root_person_id
         FROM trees t JOIN tree_memberships m ON m.tree_id = t.id
         WHERE t.id = $1 AND m.account_id = $2",
    )
    .bind(tree_id)
    .bind(auth.account.id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| ApiError::internal_from("could not read a tree", e))?
    .ok_or_else(ApiError::not_found_resource)?;
    Ok(Json(row.into_tree()?))
}
