//! The PostgreSQL-to-Neo4j write path (J-01 wave contract, plan #60, Write path; docs/TECHNICAL.md,
//! Writes to both stores).
//!
//! The two databases can't share a transaction, so a graph change is written as a row in
//! `graph_outbox`, in the same PostgreSQL transaction as the records it belongs to. After the
//! transaction commits, the request applies the row to Neo4j at once (`apply_now`) and marks it
//! applied. If Neo4j is down, the row stays pending and the worker (`spawn_worker`) retries it
//! every `OUTBOX_RETRY_SECONDS`, with backoff, until the graph catches up.
//!
//! Rows of one tree are applied in id order (UUIDv7, so creation order): a row is applied only
//! when no earlier row of its tree is pending. Every operation is idempotent (MERGE and SET),
//! so applying a row twice, by the request and the worker at once, is harmless while no later row
//! changes the same data.
//!
//! Known limit: nothing serialises the rows of one tree yet. With overlapping transactions, a row
//! with an earlier id can commit after a later one was applied, and the worker can replay a row
//! after a newer one. Today each tree gets a single row, so neither can happen. Before edits
//! write more rows (TASK-015), lock the tree while enqueuing and while applying.
//!
//! Every query takes its values as parameters; nothing is built from strings.

use std::time::Duration;

use neo4rs::{Query, query};
use serde::{Deserialize, Serialize};
use sqlx::{PgConnection, types::Json};
use uuid::Uuid;

use crate::{error::ApiError, state::AppState};

/// How long one row may take to apply before it counts as failed.
pub const APPLY_TIMEOUT: Duration = Duration::from_secs(5);
/// Longest `last_error` kept, in characters.
const MAX_ERROR_LENGTH: usize = 500;
/// The backoff doubles the retry interval after each failure, up to this many times (×64).
const MAX_BACKOFF_DOUBLINGS: i32 = 6;
/// Trees the worker looks at per pass.
const WORKER_BATCH: i64 = 100;

/// One change to the graph. Stored as JSON in `graph_outbox.operation` (a list of these), so
/// variants are only ever added, never changed: pending rows must still apply after an upgrade.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum GraphOp {
    /// A `Tree` node.
    CreateTree { tree_id: Uuid, name: String },
    /// A `Person` node in its tree (`IN_TREE`).
    CreatePerson {
        person_id: Uuid,
        tree_id: Uuid,
        kind: String,
        given_name: String,
        family_name: Option<String>,
        account_id: Option<Uuid>,
    },
}

impl GraphOp {
    /// The Cypher for this operation, with its values as parameters.
    pub fn to_query(&self) -> Query {
        match self {
            Self::CreateTree { tree_id, name } => {
                query("MERGE (t:Tree {id: $tree_id}) SET t.name = $name")
                    .param("tree_id", tree_id.to_string())
                    .param("name", name.as_str())
            }
            Self::CreatePerson {
                person_id,
                tree_id,
                kind,
                given_name,
                family_name,
                account_id,
            } => query(
                "MERGE (t:Tree {id: $tree_id})
                 MERGE (p:Person {id: $person_id})
                 SET p.tree_id = $tree_id, p.kind = $kind, p.given_name = $given_name,
                     p.family_name = $family_name, p.account_id = $account_id
                 MERGE (p)-[:IN_TREE]->(t)",
            )
            .param("tree_id", tree_id.to_string())
            .param("person_id", person_id.to_string())
            .param("kind", kind.as_str())
            .param("given_name", given_name.as_str())
            .param("family_name", family_name.clone())
            .param("account_id", account_id.map(|a| a.to_string())),
        }
    }
}

/// Neo4j constraints and indexes, created at startup and again until they succeed. Each is
/// `IF NOT EXISTS`, so running them again changes nothing.
pub const SCHEMA: &[&str] = &[
    "CREATE CONSTRAINT tree_id IF NOT EXISTS FOR (t:Tree) REQUIRE t.id IS UNIQUE",
    "CREATE CONSTRAINT person_id IF NOT EXISTS FOR (p:Person) REQUIRE p.id IS UNIQUE",
    "CREATE CONSTRAINT place_id IF NOT EXISTS FOR (p:Place) REQUIRE p.id IS UNIQUE",
    "CREATE CONSTRAINT event_id IF NOT EXISTS FOR (e:Event) REQUIRE e.id IS UNIQUE",
    // People are found by tree (every graph query is scoped to allowed tree IDs) and by the
    // account that claimed them.
    "CREATE INDEX person_tree_id IF NOT EXISTS FOR (p:Person) ON (p.tree_id)",
    "CREATE INDEX person_account_id IF NOT EXISTS FOR (p:Person) ON (p.account_id)",
];

/// Creates the constraints and indexes in `SCHEMA`.
pub async fn ensure_schema(state: &AppState) -> Result<(), neo4rs::Error> {
    let g = state.neo4j.graph().await?;
    for statement in SCHEMA {
        if let Err(e) = g.run(query(statement)).await {
            state.neo4j.reset().await;
            return Err(e);
        }
    }
    Ok(())
}

/// Writes `ops` as one outbox row in the caller's transaction; returns the row's id.
pub async fn enqueue(
    tx: &mut PgConnection,
    tree_id: Uuid,
    account_id: Option<Uuid>,
    ops: Vec<GraphOp>,
) -> Result<Uuid, ApiError> {
    let id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO graph_outbox (id, tree_id, account_id, operation) VALUES ($1, $2, $3, $4)",
    )
    .bind(id)
    .bind(tree_id)
    .bind(account_id)
    .bind(Json(ops))
    .execute(tx)
    .await
    .map_err(|e| ApiError::internal_from("could not write a graph change", e))?;
    Ok(id)
}

/// After the transaction that wrote `outbox_id` committed: applies it to Neo4j now, unless an
/// earlier change of the same tree is still pending (then the worker applies both, in order).
/// Never fails the request: a failure leaves the row for the worker.
pub async fn apply_now(state: &AppState, tree_id: Uuid, outbox_id: Uuid) {
    let earlier: Result<bool, sqlx::Error> = sqlx::query_scalar(
        "SELECT EXISTS (SELECT 1 FROM graph_outbox
                        WHERE tree_id = $1 AND applied_at IS NULL AND id < $2)",
    )
    .bind(tree_id)
    .bind(outbox_id)
    .fetch_one(&state.pg)
    .await;
    match earlier {
        Ok(false) => {
            if let Err(e) = apply_row(state, outbox_id).await {
                tracing::warn!(error = %e, %outbox_id, "graph change not applied yet; the worker will retry it");
            }
        }
        Ok(true) => {
            tracing::info!(%outbox_id, "an earlier graph change of this tree is pending; the worker applies both");
        }
        Err(e) => tracing::warn!(error = %e, %outbox_id, "could not check the graph outbox"),
    }
}

/// Applies every pending row of `tree_id`, oldest first, stopping at the first that fails.
/// Returns how many were applied.
pub async fn apply_tree(state: &AppState, tree_id: Uuid) -> Result<usize, String> {
    let ids: Vec<Uuid> = sqlx::query_scalar(
        "SELECT id FROM graph_outbox WHERE tree_id = $1 AND applied_at IS NULL ORDER BY id",
    )
    .bind(tree_id)
    .fetch_all(&state.pg)
    .await
    .map_err(|e| e.to_string())?;
    let mut applied = 0;
    for id in ids {
        apply_row(state, id).await?;
        applied += 1;
    }
    Ok(applied)
}

/// One worker pass: applies the pending rows of every tree whose oldest pending row is due (up to
/// `WORKER_BATCH` trees). Newer rows wait for the oldest, so its backoff holds for the whole tree.
/// Returns how many were applied.
pub async fn apply_due(state: &AppState) -> usize {
    let trees: Vec<Uuid> = match sqlx::query_scalar(
        "SELECT tree_id FROM (
             SELECT DISTINCT ON (tree_id) tree_id, id, next_attempt_at FROM graph_outbox
             WHERE applied_at IS NULL ORDER BY tree_id, id
         ) oldest
         WHERE next_attempt_at <= now() ORDER BY id LIMIT $1",
    )
    .bind(WORKER_BATCH)
    .fetch_all(&state.pg)
    .await
    {
        Ok(t) => t,
        Err(e) => {
            tracing::warn!(error = %e, "could not read the graph outbox");
            return 0;
        }
    };
    let mut applied = 0;
    for tree_id in trees {
        match apply_tree(state, tree_id).await {
            Ok(n) => applied += n,
            Err(e) => tracing::warn!(error = %e, %tree_id, "graph changes still pending"),
        }
    }
    applied
}

/// Starts the worker: every `OUTBOX_RETRY_SECONDS` it creates the Neo4j schema (until that
/// succeeds once) and applies pending graph changes.
pub fn spawn_worker(state: AppState) -> tokio::task::JoinHandle<()> {
    tokio::spawn(async move {
        let interval = Duration::from_secs(state.config.outbox_retry_seconds);
        let mut schema_ready = false;
        loop {
            if !schema_ready {
                match tokio::time::timeout(APPLY_TIMEOUT, ensure_schema(&state)).await {
                    Ok(Ok(())) => {
                        schema_ready = true;
                        tracing::info!("neo4j constraints and indexes are in place");
                    }
                    Ok(Err(e)) => {
                        tracing::warn!(error = %e, "neo4j schema not created yet; retrying")
                    }
                    Err(_) => {
                        state.neo4j.reset().await;
                        tracing::warn!("neo4j schema timed out; retrying");
                    }
                }
            }
            let applied = apply_due(&state).await;
            if applied > 0 {
                tracing::info!(applied, "applied pending graph changes");
            }
            tokio::time::sleep(interval).await;
        }
    })
}

/// Applies one row in a Neo4j transaction and marks it applied; on failure records the error
/// and when to try again.
async fn apply_row(state: &AppState, outbox_id: Uuid) -> Result<(), String> {
    let ops = load_ops(state, outbox_id).await?;
    let Some(ops) = ops else { return Ok(()) }; // applied meanwhile
    let result = match tokio::time::timeout(APPLY_TIMEOUT, run_ops(state, &ops)).await {
        Ok(r) => r.map_err(|e| e.to_string()),
        Err(_) => Err(format!("timed out after {} s", APPLY_TIMEOUT.as_secs())),
    };
    match result {
        Ok(()) => {
            sqlx::query(
                "UPDATE graph_outbox SET applied_at = now() WHERE id = $1 AND applied_at IS NULL",
            )
            .bind(outbox_id)
            .execute(&state.pg)
            .await
            .map_err(|e| e.to_string())?;
            Ok(())
        }
        Err(e) => {
            state.neo4j.reset().await;
            let message: String = e.chars().take(MAX_ERROR_LENGTH).collect();
            let recorded = sqlx::query(
                "UPDATE graph_outbox
                 SET attempts = attempts + 1, last_error = $2,
                     next_attempt_at = now() + make_interval(secs => $3::double precision * power(2, least(attempts, $4)))
                 WHERE id = $1 AND applied_at IS NULL",
            )
            .bind(outbox_id)
            .bind(&message)
            .bind(state.config.outbox_retry_seconds as f64)
            .bind(MAX_BACKOFF_DOUBLINGS)
            .execute(&state.pg)
            .await;
            if let Err(db) = recorded {
                tracing::warn!(error = %db, %outbox_id, "could not record a graph change failure");
            }
            Err(message)
        }
    }
}

/// The operations of a pending row; `None` when the row is already applied.
async fn load_ops(state: &AppState, outbox_id: Uuid) -> Result<Option<Vec<GraphOp>>, String> {
    let row: Option<Json<Vec<GraphOp>>> = sqlx::query_scalar(
        "SELECT operation FROM graph_outbox WHERE id = $1 AND applied_at IS NULL",
    )
    .bind(outbox_id)
    .fetch_optional(&state.pg)
    .await
    .map_err(|e| e.to_string())?;
    Ok(row.map(|Json(ops)| ops))
}

/// Runs `ops` in one Neo4j transaction: all of them apply, or none.
async fn run_ops(state: &AppState, ops: &[GraphOp]) -> Result<(), neo4rs::Error> {
    let g = state.neo4j.graph().await?;
    let mut txn = g.start_txn().await?;
    for op in ops {
        txn.run(op.to_query()).await?;
    }
    txn.commit().await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn operations_keep_their_json_shape() {
        // Pending rows are stored as this JSON, so it must stay readable after upgrades.
        let tree_id = Uuid::parse_str("01939d6e-7f3a-7c2b-9d4e-5f6a7b8c9d0e").unwrap();
        let ops = vec![
            GraphOp::CreateTree {
                tree_id,
                name: "Ada's family".into(),
            },
            GraphOp::CreatePerson {
                person_id: tree_id,
                tree_id,
                kind: "human".into(),
                given_name: "Ada".into(),
                family_name: None,
                account_id: None,
            },
        ];
        let json = serde_json::to_value(&ops).unwrap();
        assert_eq!(json[0]["op"], "create_tree");
        assert_eq!(json[1]["op"], "create_person");
        assert_eq!(json[1]["given_name"], "Ada");
        let back: Vec<GraphOp> = serde_json::from_value(json).unwrap();
        assert_eq!(back, ops);
    }

    #[test]
    fn schema_statements_are_idempotent() {
        assert!(SCHEMA.iter().all(|s| s.contains("IF NOT EXISTS")));
    }
}
