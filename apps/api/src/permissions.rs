//! Tree permissions (J-01 wave contract, plan #60, Trees and permissions), read from
//! `tree_memberships` in PostgreSQL. Every handler that touches a tree calls `require_view` or
//! `require_edit` before any graph query, and passes only the tree IDs these allow into the
//! graph (docs/TECHNICAL.md, Graph model).
//!
//! Non-members get 404 `not_found` for a tree and anything in it, the same as for one that
//! doesn't exist (BR-001); members whose role can't edit get 403 `forbidden`.

use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use utoipa::ToSchema;
use uuid::Uuid;

use crate::error::ApiError;

/// A member's role in a tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ToSchema)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Owner,
    Contributor,
    Viewer,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Owner => "owner",
            Self::Contributor => "contributor",
            Self::Viewer => "viewer",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "owner" => Some(Self::Owner),
            "contributor" => Some(Self::Contributor),
            "viewer" => Some(Self::Viewer),
            _ => None,
        }
    }

    /// Whether this role may view the tree: every member may.
    pub fn can_view(self) -> bool {
        true
    }

    /// Whether this role may change the tree: owners and contributors.
    pub fn can_edit(self) -> bool {
        matches!(self, Self::Owner | Self::Contributor)
    }
}

/// The caller's role in `tree_id`, or `None` when they aren't a member (or the tree doesn't
/// exist).
pub async fn role(pg: &PgPool, account_id: Uuid, tree_id: Uuid) -> Result<Option<Role>, ApiError> {
    let role: Option<String> = sqlx::query_scalar(
        "SELECT role FROM tree_memberships WHERE tree_id = $1 AND account_id = $2",
    )
    .bind(tree_id)
    .bind(account_id)
    .fetch_optional(pg)
    .await
    .map_err(|e| ApiError::internal_from("could not read a tree membership", e))?;
    match role {
        None => Ok(None),
        Some(r) => Role::parse(&r)
            .map(Some)
            .ok_or_else(|| ApiError::internal_from("unknown role in tree_memberships", r)),
    }
}

/// The caller's role, if it may view `tree_id`; 404 `not_found` otherwise.
pub async fn require_view(pg: &PgPool, account_id: Uuid, tree_id: Uuid) -> Result<Role, ApiError> {
    match role(pg, account_id, tree_id).await? {
        Some(r) if r.can_view() => Ok(r),
        _ => Err(ApiError::not_found_resource()),
    }
}

/// The caller's role, if it may change `tree_id`; 404 `not_found` for non-members and 403
/// `forbidden` for members who can't edit.
pub async fn require_edit(pg: &PgPool, account_id: Uuid, tree_id: Uuid) -> Result<Role, ApiError> {
    let r = require_view(pg, account_id, tree_id).await?;
    if r.can_edit() {
        Ok(r)
    } else {
        Err(ApiError::forbidden())
    }
}

/// A tree ID from a path. Anything that isn't a UUID is treated like a tree the caller can't
/// see, so a malformed ID and a missing one get the same 404.
pub fn parse_tree_id(raw: &str) -> Result<Uuid, ApiError> {
    Uuid::parse_str(raw).map_err(|_| ApiError::not_found_resource())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_owners_and_contributors_edit() {
        assert!(Role::Owner.can_edit());
        assert!(Role::Contributor.can_edit());
        assert!(!Role::Viewer.can_edit());
        assert!(Role::Viewer.can_view());
    }

    #[test]
    fn roles_round_trip() {
        for r in [Role::Owner, Role::Contributor, Role::Viewer] {
            assert_eq!(Role::parse(r.as_str()), Some(r));
        }
        assert_eq!(Role::parse("admin"), None);
    }

    #[test]
    fn malformed_tree_ids_are_not_found() {
        assert_eq!(parse_tree_id("not-a-uuid").unwrap_err().code, "not_found");
        assert!(parse_tree_id("01939d6e-7f3a-7c2b-9d4e-5f6a7b8c9d0e").is_ok());
    }
}
