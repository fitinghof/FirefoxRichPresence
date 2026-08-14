mod error;
mod presence_parser;
mod routes;
mod types;

use std::{io::ErrorKind::IsADirectory, sync::Arc};

use axum::{
    Router,
    http::{HeaderValue, Method},
    routing::post,
};

use discord_rich_presence::{
    DiscordIpc, DiscordIpcClient,
    activity::{self, Activity, ActivityType::Playing},
};
use routes::tab_changed;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;
use tower_http::cors::{Any, CorsLayer};

use types::{AppState, Presence};

use crate::error::{Error, Result};
use crate::types::{Config, Page};

#[tokio::main]
async fn main() -> Result<()> {
    let client_id = "1537760202512928790";

    let (tx, mut rx) = mpsc::channel::<Page>(32);

    let app_state = AppState::new(tx);

    tokio::task::spawn_blocking(move || -> Result<()> {
        let mut discord = DiscordIpcClient::new(client_id);

        discord.connect().unwrap();

        let config = serde_yaml::from_reader(std::fs::File::open("config.yaml").map_err(|e| {
            println!("{:?}", e);
            Error::InvalidConfig
        })?)
        .expect("Failed to load config");

        let parser = presence_parser::PresenceParser::new(config);

        // Receive presence updates from the HTTP server.
        while let Some(page) = rx.blocking_recv() {
            if let Some(presence) = parser.parse_presence(page)? {
                discord
                    .set_activity(
                        Activity::new()
                            .activity_type(Playing)
                            .name(presence.name)
                            .details(presence.details)
                            .assets(
                                activity::Assets::new().large_image(presence.image.to_string()),
                            ),
                    )
                    .map_err(|_| Error::InvalidConfig)?;
            } else {
                discord
                    .clear_activity()
                    .map_err(|_| Error::DiscordApiFailure)?;
            }
        }

        discord.close().unwrap();
        Ok(())
    });

    let cors = CorsLayer::new()
        .allow_methods([Method::POST, Method::GET])
        .allow_headers([http::header::CONTENT_TYPE])
        .allow_origin(
            "http://127.0.0.1:3000/tab_changed"
                .parse::<HeaderValue>()
                .unwrap(),
        );

    let app = Router::new()
        //
        .route("/tab_changed", post(tab_changed))
        .with_state(app_state)
        .layer(CorsLayer::very_permissive());

    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000")
        .await
        .expect("Failed to setup axum listener");

    axum::serve(listener, app).await.unwrap();

    Ok(())
}
