use crate::helpers::attribute_helpers::AttributeWrapper;
use crate::structs::errors::RavelryError;
use crate::structs::pattern::{ApiPatternData, ApiPatternItemWrapper, ApiPatternWrapper};
use futures::{StreamExt, TryStreamExt, stream};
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

    pub async fn search_for_pattern_by_permalink(
        &self,
        permalink: String,
    ) -> Result<ApiPatternWrapper, RavelryError> {
        let params = Some(vec![("page_size", "1"), ("query", &permalink)]);
        let pattern = self
            .get_from_api(self.base_url.clone() + &self.pattern_endpoint, params)
            .await?;
        Ok(pattern)
    }

    pub fn read_pattern_list_from_file() -> Result<String, RavelryError> {
        Ok(fs::read_to_string("./src/data/patterns.json")?)
    }

    pub async fn get_patterns_by_id_from_api(
        &self,
        pattern_list: ApiPatternWrapper,
    ) -> Result<Vec<ApiPatternData>, RavelryError> {
        Ok(stream::iter(pattern_list.patterns)
            .map(|item| async move {
                let data = self.get_pattern(item.id).await?;

                Ok::<ApiPatternData, RavelryError>(ApiPatternData { ..data.pattern })
            })
            .buffer_unordered(10)
            .try_collect::<Vec<_>>()
            .await?)
    }

    pub async fn get_pattern(&self, id: u32) -> Result<ApiPatternItemWrapper, RavelryError> {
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

    pub async fn get_patterns(&self, n: usize) -> Result<ApiPatternWrapper, RavelryError> {
        let n_str = n.to_string();
        let params = Some(vec![("page_size", n_str.as_str())]);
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

        let response = response.error_for_status()?;

        let body = response.text().await?;
        println!("API response body: {}", body);

        let item = serde_json::from_str::<T>(&body)?;

        Ok(item)
    }

    // pub fn save_list_to_file(final_list: &Vec<PatternItem>) -> Result<(), RavelryError> {
    //     let json = serde_json::to_string_pretty(final_list).unwrap();
    //     Ok(fs::write("final.json", json)?)
    // }
}
