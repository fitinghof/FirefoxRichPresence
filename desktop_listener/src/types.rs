use serde::{Deserialize, Serialize};
use std::{collections::HashMap, default};
use tokio::sync::mpsc;
use url::Url;

#[derive(Debug, Serialize, Deserialize)]
pub struct Config {
    pub sites: HashMap<String, Site>,
}
impl Default for Config {
    fn default() -> Self {
        Config {
            sites: HashMap::new(),
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Site {
    pub base_url: Url,
    pub name: String,
    pub details: String,
    pub image: Url,

    #[serde(default)]
    pub sub_urls: Vec<SubUrl>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct SubUrl {
    pub path: String,
    pub name: Option<String>,
    pub details: Option<String>,
    pub image: Option<Url>,
}

#[derive(Debug, Clone)]
pub struct AppState {
    pub tx: mpsc::Sender<Page>,
}

impl AppState {
    pub fn new(tx: mpsc::Sender<Page>) -> Self {
        AppState { tx }
    }
}

#[derive(Debug)]
pub struct Presence {
    pub details: String,
    pub name: String,
    pub image: Url,
}

impl Presence {
    pub fn new(name: String, details: String, image: Url) -> Self {
        Presence {
            details,
            name,
            image,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Page {
    pub url: Url,
    pub title: String,
}
