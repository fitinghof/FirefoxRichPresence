use std::sync::mpsc::SendError;

use crate::AppState;
use crate::types::{Page, Presence};
use axum::{extract::State, response::IntoResponse};
use discord_rich_presence::{DiscordIpc, activity::Activity};

pub async fn tab_changed(
    State(app_state): State<AppState>,
    axum::Json(page): axum::Json<Page>,
) -> impl IntoResponse {
    app_state.tx.send(page).await.unwrap();
}
