//! Integration tests for trees, tree permissions and the graph write path (TASK-014; J-01 wave
//! contract, plan #60). They run the full router in-process against the local PostgreSQL and
//! Neo4j (`just db-up`) and apply the migrations first. Every test uses its own accounts.

use std::time::{Duration, Instant};

use api::{config::Config, graph, permissions, state::AppState};
use axum::{
    Router,
    body::Body,
    http::{Method, Request, StatusCode, header},
    response::Response,
};
use http_body_util::BodyExt;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::OnceCell;
use tower::ServiceExt;
use uuid::Uuid;

const PASSWORD: &str = "correct horse battery";
/// Nothing listens here, so Neo4j looks stopped.
const DOWN_NEO4J: &str = "bolt://127.0.0.1:1";

fn config(overrides: &[(&str, &str)]) -> Config {
    let overrides: Vec<(String, String)> = overrides
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect();
    Config::from_lookup(|name| {
        overrides
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.clone())
            .or_else(|| std::env::var(name).ok())
    })
    .unwrap()
}

/// The app, its state and its database pool. Once per test run, the migrations are applied and
/// the Neo4j constraints created, as the api does at startup: Neo4j holds writes while it builds
/// a new constraint, so creating them while tests write would make those writes time out.
async fn setup(overrides: &[(&str, &str)]) -> (Router, AppState, PgPool) {
    static READY: OnceCell<()> = OnceCell::const_new();
    READY
        .get_or_init(|| async {
            let ready = AppState::new(&config(&[])).unwrap();
            sqlx::migrate!("./migrations")
                .run(&ready.pg)
                .await
                .expect("migrations apply; is `just db-up` running?");
            graph::ensure_schema(&ready)
                .await
                .expect("neo4j answers; is `just db-up` running?");
        })
        .await;
    let c = config(overrides);
    let state = AppState::new(&c).unwrap();
    let pg = state.pg.clone();
    (api::app_with(api::routes(), state.clone(), &c), state, pg)
}

async fn send(app: &Router, req: Request<Body>) -> Response {
    app.clone().oneshot(req).await.unwrap()
}

async fn json_body(res: Response) -> Value {
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    if bytes.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(&bytes).unwrap()
}

fn request(method: Method, path: &str, token: &str, body: Option<Value>) -> Request<Body> {
    let b = Request::builder()
        .method(method)
        .uri(path)
        .header(header::AUTHORIZATION, format!("Bearer {token}"));
    match body {
        Some(v) => b
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(v.to_string()))
            .unwrap(),
        None => b.body(Body::empty()).unwrap(),
    }
}

/// A new account with a token session: (token, account id).
async fn member(app: &Router, name: &str) -> (String, Uuid) {
    let email = format!("{name}-{}@example.test", Uuid::new_v4().simple());
    let res = send(
        app,
        Request::post("/v1/auth/signup")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({"email": email, "password": PASSWORD, "display_name": name, "session": "token"})
                    .to_string(),
            ))
            .unwrap(),
    )
    .await;
    assert_eq!(res.status(), StatusCode::CREATED);
    let body = json_body(res).await;
    (
        body["token"].as_str().unwrap().to_string(),
        Uuid::parse_str(body["account"]["id"].as_str().unwrap()).unwrap(),
    )
}

async fn create_tree(app: &Router, token: &str, body: Value) -> Response {
    send(app, request(Method::POST, "/v1/trees", token, Some(body))).await
}

/// The Person in Neo4j with `person_id`, in tree `tree_id`: (given_name, account_id).
async fn graph_person(
    state: &AppState,
    tree_id: &str,
    person_id: &str,
) -> Option<(String, Option<String>)> {
    let g = state
        .neo4j
        .graph()
        .await
        .expect("neo4j answers; is `just db-up` running?");
    let mut rows = g
        .execute(
            neo4rs::query(
                "MATCH (p:Person {id: $person})-[:IN_TREE]->(t:Tree {id: $tree})
                 RETURN p.given_name AS given_name, p.account_id AS account_id",
            )
            .param("person", person_id)
            .param("tree", tree_id),
        )
        .await
        .unwrap();
    let row = rows.next().await.unwrap()?;
    Some((
        row.get::<String>("given_name").unwrap(),
        row.get::<Option<String>>("account_id").unwrap(),
    ))
}

/// Makes the pending graph changes of `tree_id` due now, instead of after their backoff.
async fn make_due(pg: &PgPool, tree_id: Uuid) {
    sqlx::query(
        "UPDATE graph_outbox SET next_attempt_at = now() WHERE tree_id = $1 AND applied_at IS NULL",
    )
    .bind(tree_id)
    .execute(pg)
    .await
    .unwrap();
}

/// How many graph changes of `tree_id` are pending.
async fn pending(pg: &PgPool, tree_id: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM graph_outbox WHERE tree_id = $1 AND applied_at IS NULL",
    )
    .bind(tree_id)
    .fetch_one(pg)
    .await
    .unwrap()
}

#[tokio::test]
async fn a_new_tree_is_private_owned_and_opens_on_its_creator() {
    let (app, state, pg) = setup(&[]).await;
    let (token, account_id) = member(&app, "Ada").await;

    let res = create_tree(&app, &token, json!({"name": "  The Lovelace family  "})).await;
    assert_eq!(res.status(), StatusCode::CREATED);
    let tree = json_body(res).await;
    assert_eq!(tree["name"], "The Lovelace family");
    assert_eq!(tree["visibility"], "private");
    assert_eq!(tree["requires_approval"], true);
    assert_eq!(tree["fictional"], false);
    assert_eq!(tree["role"], "owner");
    let tree_id = tree["id"].as_str().unwrap();
    let person_id = tree["root_person_id"].as_str().unwrap();
    assert_eq!(Uuid::parse_str(tree_id).unwrap().get_version_num(), 7);

    // The first person is the creator, in the graph and linked to the account.
    assert_eq!(
        graph_person(&state, tree_id, person_id).await,
        Some(("Ada".to_string(), Some(account_id.to_string())))
    );
    // ... written through the outbox, which is marked applied.
    let tree_uuid = Uuid::parse_str(tree_id).unwrap();
    let outbox_row = || {
        sqlx::query_as::<_, (bool, i32, Option<String>)>(
            "SELECT applied_at IS NOT NULL, attempts, last_error FROM graph_outbox WHERE tree_id = $1",
        )
        .bind(tree_uuid)
        .fetch_one(&pg)
    };
    let (applied, attempts, last_error) = outbox_row().await.unwrap();
    if !applied {
        // Under load, Neo4j can commit just after the apply's timeout fires, so the change is in
        // the graph but its row stays pending. The worker retries it; MERGE makes that harmless.
        // Any other failure is a bug.
        let error = last_error.unwrap_or_default();
        assert!(error.starts_with("timed out"), "apply failed: {error}");
        // (Another test's worker may have retried it already, so the count isn't checked.)
        assert!(graph::apply_tree(&state, tree_uuid).await.is_ok());
        assert!(outbox_row().await.unwrap().0, "the retry marks it applied");
    } else {
        assert_eq!(attempts, 0);
    }

    let res = send(
        &app,
        request(Method::GET, &format!("/v1/trees/{tree_id}"), &token, None),
    )
    .await;
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(json_body(res).await, tree);
}

#[tokio::test]
async fn fictional_is_stored_and_returned() {
    let (app, _, _) = setup(&[]).await;
    let (token, _) = member(&app, "Bilbo").await;
    let tree =
        json_body(create_tree(&app, &token, json!({"name": "Bag End", "fictional": true})).await)
            .await;
    assert_eq!(tree["fictional"], true);

    let got = json_body(
        send(
            &app,
            request(
                Method::GET,
                &format!("/v1/trees/{}", tree["id"].as_str().unwrap()),
                &token,
                None,
            ),
        )
        .await,
    )
    .await;
    assert_eq!(got["fictional"], true);
    let list = json_body(send(&app, request(Method::GET, "/v1/trees", &token, None)).await).await;
    assert_eq!(list["trees"][0]["id"], tree["id"]);
    assert_eq!(list["trees"][0]["fictional"], true);
}

#[tokio::test]
async fn the_list_has_only_the_callers_trees_with_their_role() {
    let (app, _, _) = setup(&[]).await;
    let (ada, _) = member(&app, "Ada").await;
    let (bob, _) = member(&app, "Bob").await;
    let first = json_body(create_tree(&app, &ada, json!({"name": "First"})).await).await;
    let second = json_body(create_tree(&app, &ada, json!({"name": "Second"})).await).await;
    create_tree(&app, &bob, json!({"name": "Bob's"})).await;

    let list = json_body(send(&app, request(Method::GET, "/v1/trees", &ada, None)).await).await;
    let trees = list["trees"].as_array().unwrap();
    assert_eq!(trees.len(), 2);
    // Newest first.
    assert_eq!(trees[0]["id"], second["id"]);
    assert_eq!(trees[1]["id"], first["id"]);
    assert!(trees.iter().all(|t| t["role"] == "owner"));
}

#[tokio::test]
async fn non_members_and_signed_out_callers_cant_see_a_tree() {
    let (app, _, _) = setup(&[]).await;
    let (ada, _) = member(&app, "Ada").await;
    let (eve, _) = member(&app, "Eve").await;
    let tree = json_body(create_tree(&app, &ada, json!({"name": "Private"})).await).await;
    let path = format!("/v1/trees/{}", tree["id"].as_str().unwrap());

    // A non-member gets the same 404 as for a tree that doesn't exist (BR-001).
    for p in [
        path.clone(),
        format!("/v1/trees/{}", Uuid::now_v7()),
        "/v1/trees/not-a-uuid".into(),
    ] {
        let res = send(&app, request(Method::GET, &p, &eve, None)).await;
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{p}");
        assert_eq!(json_body(res).await["error"]["code"], "not_found");
    }
    let empty = json_body(send(&app, request(Method::GET, "/v1/trees", &eve, None)).await).await;
    assert_eq!(empty["trees"], json!([]));

    for (method, p) in [
        (Method::GET, path.as_str()),
        (Method::GET, "/v1/trees"),
        (Method::POST, "/v1/trees"),
    ] {
        let res = send(
            &app,
            Request::builder()
                .method(method)
                .uri(p)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(res.status(), StatusCode::UNAUTHORIZED, "{p}");
    }
}

#[tokio::test]
async fn members_who_cant_edit_are_forbidden() {
    let (app, _, pg) = setup(&[]).await;
    let (ada, _) = member(&app, "Ada").await;
    let (vic, vic_id) = member(&app, "Vic").await;
    let tree = json_body(create_tree(&app, &ada, json!({"name": "Shared"})).await).await;
    let tree_id = Uuid::parse_str(tree["id"].as_str().unwrap()).unwrap();
    // Invitations come in M2; add a viewer directly.
    sqlx::query(
        "INSERT INTO tree_memberships (tree_id, account_id, role) VALUES ($1, $2, 'viewer')",
    )
    .bind(tree_id)
    .bind(vic_id)
    .execute(&pg)
    .await
    .unwrap();

    let got = json_body(
        send(
            &app,
            request(Method::GET, &format!("/v1/trees/{tree_id}"), &vic, None),
        )
        .await,
    )
    .await;
    assert_eq!(got["role"], "viewer");
    assert_eq!(
        permissions::require_view(&pg, vic_id, tree_id)
            .await
            .unwrap(),
        permissions::Role::Viewer
    );
    let err = permissions::require_edit(&pg, vic_id, tree_id)
        .await
        .unwrap_err();
    assert_eq!((err.status, err.code), (StatusCode::FORBIDDEN, "forbidden"));
    let stranger = Uuid::now_v7();
    let err = permissions::require_edit(&pg, stranger, tree_id)
        .await
        .unwrap_err();
    assert_eq!((err.status, err.code), (StatusCode::NOT_FOUND, "not_found"));
}

#[tokio::test]
async fn tree_names_are_validated() {
    let (app, _, _) = setup(&[]).await;
    let (token, _) = member(&app, "Ada").await;
    for name in ["", "   ", &"x".repeat(101), "a\0b"] {
        let res = create_tree(&app, &token, json!({"name": name})).await;
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let body = json_body(res).await;
        assert_eq!(body["error"]["code"], "validation_failed");
        assert!(body["error"]["fields"]["name"].is_string());
    }
    let ok = create_tree(&app, &token, json!({"name": "x".repeat(100)})).await;
    assert_eq!(ok.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn cookie_sessions_need_the_csrf_header_to_create() {
    let (app, _, _) = setup(&[]).await;
    let email = format!("csrf-{}@example.test", Uuid::new_v4().simple());
    let res = send(
        &app,
        Request::post("/v1/auth/signup")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(json!({"email": email, "password": PASSWORD, "display_name": "Ada", "session": "cookie"}).to_string()))
            .unwrap(),
    )
    .await;
    let cookie = res.headers()[header::SET_COOKIE]
        .to_str()
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    let post = |csrf: bool| {
        let mut b = Request::post("/v1/trees")
            .header(header::COOKIE, cookie.clone())
            .header(header::CONTENT_TYPE, "application/json");
        if csrf {
            b = b.header("x-csrf", "1");
        }
        b.body(Body::from(json!({"name": "Cookies"}).to_string()))
            .unwrap()
    };
    let res = send(&app, post(false)).await;
    assert_eq!(res.status(), StatusCode::FORBIDDEN);
    assert_eq!(json_body(res).await["error"]["code"], "csrf_required");
    assert_eq!(send(&app, post(true)).await.status(), StatusCode::CREATED);
}

#[tokio::test]
async fn with_neo4j_down_the_tree_is_created_and_the_graph_catches_up() {
    // The api with Neo4j "stopped": nothing listens on its Bolt port.
    let (down_app, _, pg) = setup(&[("NEO4J_URI", DOWN_NEO4J)]).await;
    let (token, account_id) = member(&down_app, "Grace").await;
    let res = create_tree(&down_app, &token, json!({"name": "Offline"})).await;
    assert_eq!(res.status(), StatusCode::CREATED);
    let tree = json_body(res).await;
    let tree_id = tree["id"].as_str().unwrap();
    let person_id = tree["root_person_id"].as_str().unwrap();
    let tree_uuid = Uuid::parse_str(tree_id).unwrap();

    // The change waits in the outbox with the failure recorded and a later retry time.
    let (applied, attempts, error, waits): (bool, i32, Option<String>, bool) = sqlx::query_as(
        "SELECT applied_at IS NOT NULL, attempts, last_error, next_attempt_at > now()
         FROM graph_outbox WHERE tree_id = $1",
    )
    .bind(tree_uuid)
    .fetch_one(&pg)
    .await
    .unwrap();
    assert!(!applied);
    assert_eq!(attempts, 1);
    assert!(error.is_some());
    assert!(waits);

    // Neo4j is "back": the worker applies the change once it is due. The local database may hold
    // other pending rows, so wait for this tree rather than count what a pass applied.
    let (_, up, _) = setup(&[("OUTBOX_RETRY_SECONDS", "1")]).await;
    make_due(&pg, tree_uuid).await;
    let worker = graph::spawn_worker(up.clone());
    let deadline = Instant::now() + Duration::from_secs(30);
    while pending(&pg, tree_uuid).await > 0 {
        assert!(
            Instant::now() < deadline,
            "the worker didn't apply the change"
        );
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    worker.abort();
    assert_eq!(
        graph_person(&up, tree_id, person_id).await,
        Some(("Grace".to_string(), Some(account_id.to_string())))
    );
    // Nothing left to apply.
    assert_eq!(graph::apply_tree(&up, tree_uuid).await, Ok(0));
}

#[tokio::test]
async fn a_tree_waits_for_its_oldest_change_to_be_due() {
    let (down_app, _, pg) = setup(&[("NEO4J_URI", DOWN_NEO4J)]).await;
    let (token, account_id) = member(&down_app, "Grace").await;
    let tree = json_body(create_tree(&down_app, &token, json!({"name": "Backoff"})).await).await;
    let tree_id = Uuid::parse_str(tree["id"].as_str().unwrap()).unwrap();
    // The first change backs off for an hour; a newer change of the same tree is due now.
    sqlx::query(
        "UPDATE graph_outbox SET next_attempt_at = now() + interval '1 hour' WHERE tree_id = $1",
    )
    .bind(tree_id)
    .execute(&pg)
    .await
    .unwrap();
    let mut conn = pg.acquire().await.unwrap();
    let rename = graph::GraphOp::CreateTree {
        tree_id,
        name: "Renamed".into(),
    };
    graph::enqueue(&mut conn, tree_id, Some(account_id), vec![rename])
        .await
        .unwrap();

    let (_, up, _) = setup(&[]).await;
    graph::apply_due(&up).await;
    assert_eq!(pending(&pg, tree_id).await, 2, "the backoff holds");

    // Once the oldest is due, both apply. A pass takes a limited number of trees, so allow a few
    // in case the local database holds other pending rows.
    make_due(&pg, tree_id).await;
    for _ in 0..10 {
        graph::apply_due(&up).await;
        if pending(&pg, tree_id).await == 0 {
            break;
        }
    }
    assert_eq!(pending(&pg, tree_id).await, 0);
}

#[tokio::test]
async fn neo4j_constraints_are_created_and_creating_them_again_changes_nothing() {
    let (_, state, _) = setup(&[]).await;
    graph::ensure_schema(&state)
        .await
        .expect("neo4j answers; is `just db-up` running?");
    graph::ensure_schema(&state)
        .await
        .expect("a second run succeeds");
    let g = state.neo4j.graph().await.unwrap();
    let mut rows = g
        .execute(neo4rs::query("SHOW CONSTRAINTS YIELD name RETURN name"))
        .await
        .unwrap();
    let mut names = Vec::new();
    while let Some(row) = rows.next().await.unwrap() {
        names.push(row.get::<String>("name").unwrap());
    }
    for name in ["tree_id", "person_id", "place_id", "event_id"] {
        assert!(
            names.iter().any(|n| n == name),
            "constraint {name} in {names:?}"
        );
    }
}
