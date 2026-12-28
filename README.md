# jhipsterRustApp

This application was generated using JHipster 9.5.0 with the Rust blueprint.

## Technology Stack

- **Web Framework**: [Axum](https://github.com/tokio-rs/axum)
- **ORM**: [Diesel](https://diesel.rs/)
- **Database**: SQLite
- **Runtime**: [Tokio](https://tokio.rs/)
- **Authentication**: JWT

## Development

### Prerequisites

- Rust 1.75 or later
- Diesel CLI: `cargo install diesel_cli --no-default-features --features sqlite`

### Setup

1. Review the generated `.env` (created with working defaults including a CSPRNG-generated `JWT_SECRET`):

   ```bash
   $EDITOR .env
   ```

   `.env.example` is the sanitized template suitable for committing to git; copying it onto `.env` will replace the working `JWT_SECRET` with a sentinel placeholder that the application refuses to start with until you set a real value.

2. Start the application:

   ```bash
   cargo run
   ```

   The runtime auto-creates the SQLite directory under `target/db/` and runs Diesel migrations on startup, so the first run needs no extra steps. After adding new entities with `jhipster-rust entity <Name>`, run `diesel migration run` from the project root to update `server/src/db/schema.rs` before the next build.

The server will start at `http://localhost:8080`.

### Available Endpoints

- `GET /api/health` - Health check
- `GET /api/users` - List users (authenticated)
- `GET /api/account` - Get current user account (authenticated)
- `POST /api/authenticate` - Login

## Building for Production

```bash
cargo build --release
```

## Docker

Build and run with Docker:

```bash
docker build -t jhipsterRustApp .
docker run -p 8080:8080 jhipsterRustApp
```

## Regenerating

This project was generated with `generator-jhipster-rust` 1.0.1. That blueprint declares JHipster 9.0.0 while this project uses JHipster 9.5.0, so pass `--skip-checks` on every generation command:

```bash
jhipster-rust app --base-name jhipsterRustApp --application-type monolith \
  --client-framework angular --defaults --skip-install --skip-checks
```

`--defaults` pins SQLite + JWT. To pick another database or auth provider, drop `--defaults` and answer the prompts (still add `--skip-checks`). Note that `--db` and `--auth` are silently overridden by `--defaults`.

For a microservice or a React/Vue client, pass `--application-type microservice` or `--client-framework react|vue` instead.

## Serving the built Angular app from Rust

By default `cargo run` serves a welcome page and the Angular dev server (`npm start`) serves the UI. To serve the production build from Rust instead:

```bash
npm run build
SERVE_STATIC_FILES=true STATIC_FILES_DIR=server/dist/static cargo run
```

Then open http://localhost:8080.

## Testing

```bash
cargo test
```

## CI/CD

Generate CI/CD configuration for your project:

```bash
jhipster-rust ci-cd
```

This supports:

- **GitHub Actions** - `.github/workflows/main.yml`
- **GitLab CI** - `.gitlab-ci.yml`

### Running CI Locally

You can run GitHub Actions locally using [act](https://github.com/nektos/act):

```bash
# Install act (macOS)
brew install act

# Run the workflow
act push --container-architecture linux/amd64
```

See [CI/CD Documentation](docs/CI_CD.md) for more details.

## Project Structure

```
.
├── Cargo.toml              # Workspace manifest
├── diesel.toml             # Diesel configuration
├── migrations/             # Database migrations
└── server/
    ├── Cargo.toml          # Server crate manifest
    └── src/
        ├── main.rs         # Application entry point
        ├── lib.rs          # Library root
        ├── config/         # Configuration
        ├── db/             # Database connection
        ├── models/         # Diesel models
        ├── handlers/       # Axum route handlers
        ├── services/       # Business logic
        ├── middleware/     # Middleware (auth, etc.)
        ├── errors/         # Error types
        └── dto/            # Data transfer objects
```

## Documentation

Detailed documentation is available in the `docs/` directory:

- [Configuration Reference](docs/CONFIG.md) - All environment variables, external config, and production checklist
- [CI/CD Integration](docs/CI_CD.md) - GitHub Actions, GitLab CI, running locally with act
- [Docker Integration](docs/DOCKER.md) - Container configuration and deployment
- [Testing Guide](docs/TESTING.md) - Unit tests, integration tests, and test utilities
- [Security Guide](docs/SECURITY.md) - Authentication, authorization, and security best practices
- [Entity Generation](docs/ENTITY_GENERATION.md) - Adding new entities to your application
- [OpenAPI/Swagger](docs/OPENAPI.md) - API documentation and Swagger UI
- [SQLite Setup](docs/SQLITE.md) - Database configuration and management
- [Static File Hosting](docs/STATIC_HOSTING.md) - Serving frontend assets
