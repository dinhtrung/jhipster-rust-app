use diesel::r2d2::{self, ConnectionManager};
use diesel::sqlite::SqliteConnection;
use diesel_migrations::{embed_migrations, EmbeddedMigrations, MigrationHarness};
use std::fs;
use std::path::Path;

pub const MIGRATIONS: EmbeddedMigrations = embed_migrations!("../migrations");

pub type DbPool = r2d2::Pool<ConnectionManager<SqliteConnection>>;
pub type DbConnection = r2d2::PooledConnection<ConnectionManager<SqliteConnection>>;

/// Establishes a connection pool to the SQLite database
pub fn establish_connection_pool(database_url: &str) -> DbPool {
    // Ensure the database directory exists for SQLite
    if database_url.starts_with("sqlite://") {
        let db_path = database_url.trim_start_matches("sqlite://");
        if let Some(parent) = Path::new(db_path).parent() {
            fs::create_dir_all(parent).expect("Failed to create database directory");
        }
    }

    let manager = ConnectionManager::<SqliteConnection>::new(database_url);

    r2d2::Pool::builder()
        .max_size(10)
        .build(manager)
        .expect("Failed to create database pool")
}

/// Runs pending migrations
pub fn run_migrations(pool: &DbPool) {
    let mut conn = pool.get().expect("Failed to get connection from pool");

    tracing::info!("Running database migrations...");

    conn.run_pending_migrations(MIGRATIONS)
        .expect("Failed to run migrations");

    tracing::info!("Migrations completed successfully");
}

/// Gets a connection from the pool
pub fn get_connection(pool: &DbPool) -> DbConnection {
    pool.get().expect("Failed to get connection from pool")
}

