//! Test utilities for integration testing
//!
//! Provides helpers for setting up in-memory SQLite database and test fixtures.

use diesel::r2d2::{self, ConnectionManager};
use diesel::sqlite::SqliteConnection;
use diesel_migrations::MigrationHarness;

use crate::config::AppConfig;
use crate::db::connection::{DbPool, MIGRATIONS};
use crate::models::NewUser;
use crate::services::UserService;
use crate::AppState;

/// Creates an isolated SQLite database pool for testing
///
/// Each call creates a unique temporary database file to ensure test isolation
/// when tests run in parallel. The file is created in the system temp directory.
pub fn create_test_pool() -> DbPool {
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let db_id = COUNTER.fetch_add(1, Ordering::SeqCst);
    let thread_id = format!("{:?}", std::thread::current().id());
    let timestamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    // Create unique temp file for each test pool using counter, thread ID, and timestamp
    let db_path = std::env::temp_dir().join(format!(
        "test_db_{}_{}_{}.sqlite",
        db_id, thread_id.replace(['(', ')'], ""), timestamp
    ));
    let db_url = db_path.to_string_lossy().to_string();

    let manager = ConnectionManager::<SqliteConnection>::new(&db_url);
    let pool = r2d2::Pool::builder()
        .max_size(5)
        .build(manager)
        .expect("Failed to create test pool");

    // Run migrations
    let mut conn = pool.get().expect("Failed to get connection");
    conn.run_pending_migrations(MIGRATIONS)
        .expect("Failed to run migrations");

    pool
}

/// Creates a test configuration
pub fn create_test_config() -> AppConfig {
    AppConfig {
        app_name: "test_app".to_string(),
        app_env: "test".to_string(),
        app_port: 8080,
        app_host: "127.0.0.1".to_string(),
        app_https: false,
        database_url: ":memory:".to_string(),
        jwt_secret: "test_jwt_secret_key_for_testing_purposes_only_12345".to_string(),
        jwt_expiration_hours: 24,
        static_files_dir: None,
        serve_static_files: false,
    }
}

/// Creates a test AppState with test database
pub fn create_test_state() -> AppState {
    AppState {
        pool: create_test_pool(),
        config: create_test_config(),
    }
}

/// Gets or creates a test admin user and returns their login
///
/// If the admin user already exists (from migrations), updates the password to "admin123".
/// Otherwise creates a new admin user with password "admin123".
pub fn create_test_admin(pool: &DbPool) -> String {
    let mut conn = pool.get().expect("Failed to get connection");

    // Check if admin already exists (from migrations)
    if let Ok(_user) = UserService::find_by_login(&mut conn, "admin") {
        // Admin exists - update password to known test value
        let password_hash = UserService::hash_password("admin123").expect("Failed to hash password");
        UserService::update_password(&mut conn, "admin", &password_hash)
            .expect("Failed to update admin password");
        return "admin".to_string();
    }

    // Admin doesn't exist - create new one
    let password_hash = UserService::hash_password("admin123").expect("Failed to hash password");

    let new_user = NewUser {
        login: "admin".to_string(),
        password_hash,
        first_name: Some("Admin".to_string()),
        last_name: Some("User".to_string()),
        email: "admin@localhost".to_string(),
        activated: true,
        lang_key: Some("en".to_string()),
        image_url: None,
        created_by: Some("system".to_string()),
        created_date: Some(chrono::Utc::now().naive_utc()),
        last_modified_by: Some("system".to_string()),
        last_modified_date: Some(chrono::Utc::now().naive_utc()),
    };

    UserService::create_with_authorities(
        &mut conn,
        new_user,
        vec!["ROLE_ADMIN".to_string(), "ROLE_USER".to_string()],
    )
    .expect("Failed to create admin user");

    "admin".to_string()
}

/// Gets or creates a test regular user and returns their login
///
/// If the user already exists (from migrations), updates the password to "user123"
/// and ensures the user is activated. Otherwise creates a new user.
pub fn create_test_user(pool: &DbPool) -> String {
    let mut conn = pool.get().expect("Failed to get connection");

    // Check if user already exists (from migrations)
    if let Ok(user) = UserService::find_by_login(&mut conn, "user") {
        // User exists - update password to known test value and ensure activated
        let password_hash = UserService::hash_password("user123").expect("Failed to hash password");
        UserService::update_password(&mut conn, "user", &password_hash)
            .expect("Failed to update user password");
        // Ensure user is activated (may have been deactivated by a previous test)
        use crate::dto::UpdateUserDto;
        UserService::update(&mut conn, user.id, UpdateUserDto {
            login: None,
            first_name: None,
            last_name: None,
            email: None,
            activated: Some(true),
            lang_key: None,
            image_url: None,
            authorities: None,
        }, "system").expect("Failed to reactivate user");
        return "user".to_string();
    }

    // User doesn't exist - create new one
    let password_hash = UserService::hash_password("user123").expect("Failed to hash password");

    let new_user = NewUser {
        login: "user".to_string(),
        password_hash,
        first_name: Some("Test".to_string()),
        last_name: Some("User".to_string()),
        email: "user@localhost".to_string(),
        activated: true,
        lang_key: Some("en".to_string()),
        image_url: None,
        created_by: Some("system".to_string()),
        created_date: Some(chrono::Utc::now().naive_utc()),
        last_modified_by: Some("system".to_string()),
        last_modified_date: Some(chrono::Utc::now().naive_utc()),
    };

    UserService::create_with_authorities(
        &mut conn,
        new_user,
        vec!["ROLE_USER".to_string()],
    )
    .expect("Failed to create test user");

    "user".to_string()
}

/// Generates a valid JWT token for testing
pub fn generate_test_token(config: &AppConfig, login: &str, authorities: &[String]) -> String {
    crate::services::AuthService::generate_token(config, login, authorities, false)
        .expect("Failed to generate test token")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create_test_pool() {
        let pool = create_test_pool();
        assert!(pool.get().is_ok());
    }

    #[test]
    fn test_create_test_config() {
        let config = create_test_config();
        assert_eq!(config.app_env, "test");
        assert!(!config.jwt_secret.is_empty());
    }

    #[test]
    fn test_create_test_state() {
        let state = create_test_state();
        assert!(state.pool.get().is_ok());
        assert_eq!(state.config.app_env, "test");
    }

    #[test]
    fn test_create_test_admin() {
        let pool = create_test_pool();
        let login = create_test_admin(&pool);
        assert_eq!(login, "admin");

        // Verify user exists
        let mut conn = pool.get().unwrap();
        let user = UserService::find_by_login(&mut conn, "admin").unwrap();
        assert_eq!(user.email, "admin@localhost");
        assert!(user.activated);
    }

    #[test]
    fn test_create_test_user() {
        let pool = create_test_pool();
        let login = create_test_user(&pool);
        assert_eq!(login, "user");

        // Verify user exists
        let mut conn = pool.get().unwrap();
        let user = UserService::find_by_login(&mut conn, "user").unwrap();
        assert_eq!(user.email, "user@localhost");
    }

    #[test]
    fn test_generate_test_token() {
        let config = create_test_config();
        let token = generate_test_token(&config, "testuser", &["ROLE_USER".to_string()]);
        assert!(!token.is_empty());
        // JWT tokens have 3 parts
        assert_eq!(token.split('.').count(), 3);
    }
}
