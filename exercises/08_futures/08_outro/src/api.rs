use std::{
    error::Error,
    sync::{LazyLock, RwLock},
};

use axum::{
    http::StatusCode,
    routing::{get, patch, post},
    Json, Router,
};
use serde::Deserialize;

use crate::{
    data::{Ticket, TicketDraft, TicketPatch},
    store::{TicketId, TicketStore},
};

static STORE: LazyLock<RwLock<TicketStore>> = LazyLock::new(|| RwLock::new(TicketStore::new()));

pub async fn start_server() -> Result<(), Box<dyn Error>> {
    let app = Router::new()
        .route("/", get(root))
        .route("/get", get(get_ticket))
        .route("/create", post(create_ticket))
        .route("/update", patch(update_ticket));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await?;

    axum::serve(listener, app).await?;

    Ok(())
}

async fn root() -> &'static str {
    "Hello, World!"
}

#[derive(Deserialize)]
struct GetTicket {
    id: TicketId,
}

async fn get_ticket(Json(payload): Json<GetTicket>) -> (StatusCode, Json<Option<Ticket>>) {
    if let Some(ticket) = STORE.read().unwrap().get(payload.id) {
        let ticket: Ticket = (*ticket.read().unwrap()).clone();
        (StatusCode::OK, Json(Some(ticket)))
    } else {
        (StatusCode::NOT_FOUND, Json(None))
    }
}

async fn create_ticket(Json(payload): Json<TicketDraft>) -> (StatusCode, Json<Option<TicketId>>) {
    let id = STORE.write().unwrap().add_ticket(payload);

    (StatusCode::CREATED, Json(Some(id)))
}

async fn update_ticket(Json(payload): Json<TicketPatch>) -> (StatusCode, Json<Option<TicketId>>) {
    if let Some(ticket) = STORE.write().unwrap().get(payload.id) {
        let mut ticket = ticket.write().unwrap();

        if let Some(title) = payload.title {
            ticket.title = title;
        }
        if let Some(description) = payload.description {
            ticket.description = description;
        }
        if let Some(status) = payload.status {
            ticket.status = status;
        }

        (StatusCode::OK, Json(Some(ticket.id)))
    } else {
        (StatusCode::NOT_FOUND, Json(None))
    }
}
