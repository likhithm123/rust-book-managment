use rocket_sync_db_pools::{database};
use diesel::PgConnection;

#[database("postgres_db")]
pub struct DbConn(PgConnection);