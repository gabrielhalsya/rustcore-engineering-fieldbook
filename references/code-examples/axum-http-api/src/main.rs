use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Response},
    routing::get,
    Json, Router,
};
use serde::Serialize;
use std::{net::SocketAddr, sync::Arc};

#[derive(Clone)]
struct AppState {
    records: Arc<Vec<Record>>,
}

#[derive(Clone, Serialize)]
struct Record {
    id: u64,
    name: String,
}

#[derive(Debug)]
enum ApiError {
    NotFound,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code, message) = match self {
            Self::NotFound => (StatusCode::NOT_FOUND, "not_found", "Record was not found"),
        };
        (status, Json(ErrorBody { code, message })).into_response()
    }
}

#[derive(Serialize)]
struct ErrorBody<'a> {
    code: &'a str,
    message: &'a str,
}

async fn get_record(
    State(state): State<AppState>,
    Path(id): Path<u64>,
) -> Result<Json<Record>, ApiError> {
    let record = state.records.iter().find(|record| record.id == id)
        .cloned().ok_or(ApiError::NotFound)?;
    Ok(Json(record))
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let state = AppState {
        records: Arc::new(vec![Record { id: 1, name: "example".to_owned() }]),
    };
    let app = Router::new()
        .route("/records/{id}", get(get_record))
        .with_state(state);

    let address = SocketAddr::from(([127, 0, 0, 1], 3000));
    let listener = tokio::net::TcpListener::bind(address).await?;
    axum::serve(listener, app).await
}


#[cfg(test)]
mod tests {
    use super::*;

    fn state() -> AppState {
        AppState {
            records: Arc::new(vec![Record { id: 5, name: "five".to_owned() }]),
        }
    }

    #[tokio::test]
    async fn returns_record_for_matching_id() {
        let Json(record) = get_record(State(state()), Path(5)).await.unwrap();
        assert_eq!(record.id, 5);
        assert_eq!(record.name, "five");
    }

    #[tokio::test]
    async fn maps_missing_record_to_not_found() {
        let result = get_record(State(state()), Path(404)).await;
        assert!(matches!(result, Err(ApiError::NotFound)));
    }
}
