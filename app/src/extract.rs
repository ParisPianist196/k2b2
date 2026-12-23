use crate::errors::RavelryError;
use crate::helpers::attribute_helpers::AttributeWrapper;
use crate::pattern::{PatternFullItem, PatternFullListItem, PatternList};
use futures::{StreamExt, stream};
use reqwest::Client;
use serde::de::DeserializeOwned;
use std::env;
use std::fs;

pub struct RavelryClient {
    pub username: String,
    pub password: String,
    pub client: Client,
    base_url: String,
    pattern_endpoint: String,
    full_pattern_endpoint: String,
    attributes_endpoint: String,
}

impl RavelryClient {
    pub async fn build() -> Result<RavelryClient, std::env::VarError> {
        let username = env::var("APP_USERNAME")?;
        let password = env::var("APP_PASSWORD")?;
        let client = Client::new();
        Ok(RavelryClient {
            username,
            password,
            client,
            base_url: "https://api.ravelry.com".to_string(),
            pattern_endpoint: "/patterns/search.json".to_string(),
            full_pattern_endpoint: "/patterns".to_string(),
            attributes_endpoint: "/pattern_attributes/groups.json".to_string(),
        })
    }

    pub fn read_pattern_list_from_file() -> Result<String, RavelryError> {
        Ok(fs::read_to_string("./src/data/patterns.json")?)
    }

    pub async fn parse_pattern_items(
        &self,
        pattern_list: &String,
    ) -> Result<Vec<PatternFullListItem>, RavelryError> {
        let pattern_item_list: PatternList = serde_json::from_str(&pattern_list)?;

        let full_list = stream::iter(pattern_item_list.patterns)
            .map(|item| async move { self.get_pattern(item.id).await })
            .buffer_unordered(10)
            .collect::<Vec<_>>()
            .await;

        let final_list: Vec<PatternFullListItem> = full_list
            .iter()
            .map(|res| res.as_ref().unwrap())
            .map(|item| item.pattern.clone())
            .collect();

        Ok(final_list)
    }

    async fn get_pattern(&self, id: u32) -> Result<PatternFullItem, RavelryError> {
        Ok(self
            .get_from_api(
                format!(
                    "{}{}/{}.json",
                    self.base_url, self.full_pattern_endpoint, id
                ),
                None,
            )
            .await?)
    }

    async fn get_patterns(&self) -> Result<String, RavelryError> {
        let params = Some(vec![("page_size", "10")]);
        Ok(self
            .get_from_api(self.base_url.clone() + &self.pattern_endpoint, params)
            .await?)
    }

    pub async fn get_attributes(&self) -> Result<(), RavelryError> {
        let wrapper: AttributeWrapper = self
            .get_from_api(self.base_url.clone() + &self.attributes_endpoint, None)
            .await?;
        fs::write(
            "./src/data/attributes.json",
            serde_json::to_string(&wrapper).unwrap(),
        )?;
        Ok(())
    }

    async fn get_from_api<T>(
        &self,
        url: String,
        params: Option<Vec<(&str, &str)>>,
    ) -> Result<T, RavelryError>
    where
        T: DeserializeOwned,
    {
        let response = self
            .client
            .get(&url)
            .basic_auth(&self.username, Some(&self.password))
            .query(&params)
            .send()
            .await?;

        if response.status() == reqwest::StatusCode::NOT_FOUND {
            return Err(RavelryError::NotFound(url));
        }

        let pattern = response.error_for_status()?.json::<T>().await?;

        Ok(pattern)
    }

    pub fn save_list_to_file(final_list: &Vec<PatternFullListItem>) -> Result<(), RavelryError> {
        let json = serde_json::to_string_pretty(final_list).unwrap();
        Ok(fs::write("final.json", json)?)
    }
}
