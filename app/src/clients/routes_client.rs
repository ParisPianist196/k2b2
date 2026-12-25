use std::env;

use axum::{
    Json, Router,
    extract::Path,
    http::StatusCode,
    routing::{get, post},
};
use serde::{Deserialize, Serialize};

use crate::structs::{errors::RoutesError, pattern::PatternItem};

pub struct RoutesClient {
    pub addr: String,
    pub app: Router,
}

impl RoutesClient {
    pub async fn build() -> Result<RoutesClient, RoutesError> {
        let app = Router::new()
            .route("/", get(root))
            .route("/recommendations/{permalink}", get(recommendations))
            .route("/users", post(create_user));
        Ok(RoutesClient {
            app,
            addr: format!("0.0.0.0:{}", env::var("SERVER_PORT")?),
        })
    }
}

async fn recommendations(Path(permalink): Path<String>) -> (StatusCode, Json<Vec<PatternItem>>) {
    // Check if already exists in vdb
    // use search endpoint to get id based on permalink
    // fetch full item
    // vectorize and upsert
    // query
    let items = vec![];
    (StatusCode::OK, Json(items))
}

// basic handler that responds with a static string
pub async fn root() -> &'static str {
    "Hello, k2b2 fan!"
}

pub async fn create_user(
    // this argument tells axum to parse the request body
    // as JSON into a `CreateUser` type
    Json(payload): Json<CreateUser>,
) -> (StatusCode, Json<User>) {
    // insert your application logic here
    let user = User {
        id: 1337,
        username: payload.username,
    };

    // this will be converted into a JSON response
    // with a status code of `201 Created`
    (StatusCode::CREATED, Json(user))
}

// the input to our `create_user` handler
#[derive(Deserialize)]
pub struct CreateUser {
    username: String,
}

// the output to our `create_user` handler
#[derive(Serialize)]
pub struct User {
    id: u64,
    username: String,
}
