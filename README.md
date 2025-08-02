# Rust API with PostgreSQL

A simple REST API built with Rust and Axum framework, connected to a PostgreSQL database.

## Features

- Basic CRUD operations for users
- PostgreSQL database integration
- Environment-based configuration
- JSON request/response handling

## Prerequisites

- Rust (latest stable version)
- PostgreSQL database
- Cargo package manager

## Setup

1. Clone the repository
2. Create a PostgreSQL database
3. Update the `.env` file with your database credentials
4. Run the application

## Database Configuration

The application uses environment variables for database configuration. Create a `.env` file in the project root with the following content:

```
DATABASE_URL=postgresql://username:password@localhost:5432/database_name
```

### Setting up PostgreSQL

If you don't have PostgreSQL installed, you can install it using:

**Ubuntu/Debian:**

```bash
sudo apt update
sudo apt install postgresql postgresql-contrib
```

**macOS (with Homebrew):**

```bash
brew install postgresql
```

**Windows:**
Download from the official PostgreSQL website: <https://www.postgresql.org/download/windows/>

After installing PostgreSQL, you'll need to:

1. Start the PostgreSQL service
2. Create a database and user for the application
3. Update the `.env` file with your database credentials

## Running the Application

To run the application, use the following command:

```bash
cargo run
```

The API will be available at `http://localhost:3000`.

If you see a "Connection refused" error, it means the application cannot connect to the PostgreSQL database. Make sure:

1. PostgreSQL is running on your system
2. The database credentials in `.env` are correct
3. The specified database exists

## API Endpoints

- `GET /` - Welcome message
- `GET /users` - Get all users
- `GET /users/:id` - Get a specific user by ID
- `POST /users` - Create a new user

### Create a new user

```bash
curl -X POST http://localhost:3000/users \
  -H "Content-Type: application/json" \
  -d '{"name": "John Doe", "email": "john@example.com"}'
```

## Project Structure

- `src/main.rs` - Main application file with all API logic
- `Cargo.toml` - Project dependencies and metadata
- `.env` - Environment variables for database configuration
- `README.md` - This file

## Dependencies

- `axum` - Web framework
- `tokio` - Async runtime
- `tokio-postgres` - PostgreSQL driver
- `serde` - Serialization/deserialization
- `dotenv` - Environment variable loader
# axum-api
