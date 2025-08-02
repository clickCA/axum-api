use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use dotenv::dotenv;
use serde::{Deserialize, Serialize};
use std::{net::SocketAddr, sync::Arc};
use tokio_postgres::{Client, NoTls};

// Model for our data
#[derive(Serialize, Deserialize, Debug)]
struct User {
    id: Option<i32>,
    name: String,
    email: String,
}

// Shared state for our database connection
#[derive(Clone)]
struct AppState {
    client: Arc<Client>,
}

#[tokio::main]
async fn main() {
    dotenv().ok();

    // Database connection
    let database_url = std::env::var("DATABASE_URL").expect("DATABASE_URL must be set");
    let (client, connection) = tokio_postgres::connect(&database_url, NoTls)
        .await
        .expect("Failed to connect to database");

    // Spawn the connection to keep it alive
    tokio::spawn(async move {
        if let Err(e) = connection.await {
            eprintln!("Database connection error: {}", e);
        }
    });

    // Create tables if they don't exist
    client
        .execute(
            "CREATE TABLE IF NOT EXISTS users (
                id SERIAL PRIMARY KEY,
                name VARCHAR NOT NULL,
                email VARCHAR NOT NULL UNIQUE
            )",
            &[],
        )
        .await
        .expect("Failed to create users table");

    // Create our application with routes
    let app_state = AppState { client: Arc::new(client) };
    let app = Router::new()
        .route("/", get(root))
        .route("/users", get(get_users).post(create_user))
        .route("/users/:id", get(get_user))
        .with_state(app_state);

    // Run our application
    let addr = SocketAddr::from(([127, 0, 0, 1], 3000));
    println!("Listening on {}", addr);
    axum::serve(tokio::net::TcpListener::bind(addr).await.unwrap(), app.into_make_service())
        .await
        .unwrap();
}

// Handler for the root path
async fn root() -> &'static str {
    "Welcome to the Rust API with PostgreSQL!"
}

// Handler to get all users
async fn get_users(State(state): State<AppState>) -> Result<Json<Vec<User>>, (StatusCode, String)> {
    let rows = state
        .client
        .query("SELECT id, name, email FROM users", &[])
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?;

    let users = rows
        .into_iter()
        .map(|row| User {
            id: Some(row.get(0)),
            name: row.get(1),
            email: row.get(2),
        })
        .collect();

    Ok(Json(users))
}

// Handler to get a specific user by ID
async fn get_user(
    Path(id): Path<i32>,
    State(state): State<AppState>,
) -> Result<Json<User>, (StatusCode, String)> {
    let row = state
        .client
        .query_one("SELECT id, name, email FROM users WHERE id = $1", &[&id])
        .await
        .map_err(|_| (StatusCode::NOT_FOUND, "User not found".to_string()))?;

    let user = User {
        id: Some(row.get(0)),
        name: row.get(1),
        email: row.get(2),
    };

    Ok(Json(user))
}

// Handler to create a new user
async fn create_user(
    State(state): State<AppState>,
    Json(payload): Json<User>,
) -> Result<Json<User>, (StatusCode, String)> {
    let row = state
        .client
        .query_one(
            "INSERT INTO users (name, email) VALUES ($1, $2) RETURNING id, name, email",
            &[&payload.name, &payload.email],
        )
        .await
        .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, format!("Database error: {}", e)))?;

    let user = User {
        id: Some(row.get(0)),
        name: row.get(1),
        email: row.get(2),
    };

    Ok(Json(user))
}
