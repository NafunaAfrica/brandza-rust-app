//! Embedded SurrealDB. Runs *in-process* using the pure-Rust SurrealKV engine,
//! so the whole application ships as a single container with no separate DB
//! service. Data persists to a local directory.

use serde::Serialize;
use surrealdb::engine::local::{Db, SurrealKv};
use surrealdb::Surreal;

pub type Database = Surreal<Db>;

/// Open (or create) the embedded database at `path` and select the namespace/db.
pub async fn init(path: &str) -> surrealdb::Result<Database> {
    let db = Surreal::new::<SurrealKv>(path).await?;
    db.use_ns("brandza").use_db("site").await?;
    tracing::info!("embedded SurrealDB ready at {path}");
    Ok(db)
}

#[derive(Debug, Serialize)]
pub struct NewContact {
    pub name: String,
    pub email: String,
    pub organization: String,
    pub message: String,
}

/// Persist a CTA / booking enquiry. `created_at` is stamped by SurrealDB.
pub async fn save_contact(db: &Database, c: &NewContact) -> surrealdb::Result<()> {
    db.query(
        "CREATE contact SET \
             name = $name, \
             email = $email, \
             organization = $organization, \
             message = $message, \
             created_at = time::now()",
    )
    .bind(("name", c.name.clone()))
    .bind(("email", c.email.clone()))
    .bind(("organization", c.organization.clone()))
    .bind(("message", c.message.clone()))
    .await?
    .check()?;
    Ok(())
}
