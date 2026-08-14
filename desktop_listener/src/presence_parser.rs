use crate::error::{Error, Result};
use crate::types::{Config, Page, Presence};

use discord_rich_presence::activity::Activity;

pub struct PresenceParser {
    config: Config,
}

impl PresenceParser {
    pub fn new(config: Config) -> Self {
        Self { config }
    }

    pub fn parse_presence(&self, page: Page) -> Result<Option<Presence>> {
        let host = page.url.host().ok_or(Error::InvalidConfig)?;
        let target_config = self
            .config
            .sites
            .iter()
            .find(|(_, entry)| page.url.origin() == entry.base_url.origin())
            .map(|a| a.1);

        let Some(target_config) = target_config else {
            return Ok(None);
        };

        let mut name = &target_config.name;
        let mut details = &target_config.details;
        let mut image = &target_config.image;

        for sub_url in &target_config.sub_urls {
            if sub_url.path == page.url.path() {
                if let Some(sub_name) = &sub_url.name {
                    name = sub_name;
                }
                if let Some(sub_details) = &sub_url.details {
                    details = sub_details;
                }
                if let Some(sub_image) = &sub_url.image {
                    image = sub_image;
                }
            }
        }

        Ok(Some(Presence::new(
            name.clone(),
            details.clone(),
            image.clone(),
        )))
    }
}
