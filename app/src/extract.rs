use crate::pattern::{PatternFullItem, PatternFullListItem, PatternList};
use futures::{StreamExt, stream};
use reqwest::Client;
use std::env;
use std::fs;

pub struct RavelryClient {
    pub username: String,
    pub password: String,
    pub client: Client,
    base_url: String,
    pattern_endpoint: String,
    full_pattern_endpoint: String,
}

impl RavelryClient {
    async fn build() -> Result<RavelryClient, std::env::VarError> {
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
        })
    }

    async fn get_patterns(&self) -> Result<(), String> {
        // let params = [("page_size", "10")];
        // let res = self
        //     .client
        //     .get(self.base_url + &self.pattern_endpoint)
        //     .basic_auth(self.username, Some(self.password))
        //     .query(&params)
        //     .send()
        //     .await;
        // let patterns = match res {
        //     Ok(r) => r.text().await,
        //     Err(e) => return Err("Couldn't get patterns 1".to_string()),
        // };
        // let pattern_list: String = match patterns {
        //     Ok(p) => p,
        //     Err(e) => return Err("Couldn't get patterns 2".to_string()),
        // };

        let pattern_list: String = match fs::read_to_string("./src/patterns.json") {
            Ok(s) => s,
            Err(e) => return Err("Couldn't get patterns 3: ".to_string() + &e.to_string()),
        };

        let pattern_item_list: PatternList = match serde_json::from_str(&pattern_list) {
            Ok(list) => list,
            Err(e) => return Err("Couldn't get patterns 4: ".to_string() + &e.to_string()),
        };

        let full_list = stream::iter(pattern_item_list.patterns)
            .map(|item| async move { self.get_pattern(item.id).await })
            .buffer_unordered(10)
            .collect::<Vec<_>>()
            .await;
        println!("{:?}", full_list);
        let final_list: Vec<PatternFullListItem> = full_list
            .iter()
            .map(|res| res.as_ref().unwrap())
            .map(|item| item.pattern.clone())
            .collect();
        let json = serde_json::to_string_pretty(&final_list).unwrap();
        match fs::write("final.json", json) {
            Ok(_) => (),
            Err(e) => return Err("Couldn't get patterns 8: ".to_string() + &e.to_string()),
        };

        Ok(())
    }

    async fn get_pattern(&self, id: u32) -> Result<PatternFullItem, String> {
        let res = self
            .client
            .get(format!(
                "{}{}/{}.json",
                self.base_url, &self.full_pattern_endpoint, id,
            ))
            .basic_auth(&self.username, Some(&self.password))
            .send()
            .await;
        let unwrapped_res = match res {
            Ok(r) => r.text().await,
            Err(e) => return Err("Couldn't get patterns 5: ".to_string() + &e.to_string()),
        };
        let pattern: String = match unwrapped_res {
            Ok(p) => p,
            Err(e) => return Err("Couldn't get patterns 6: ".to_string() + &e.to_string()),
        };
        let pattern_item: PatternFullItem = match serde_json::from_str(&pattern) {
            Ok(list) => list,
            Err(e) => return Err("Couldn't get patterns 7: ".to_string() + &e.to_string()),
        };
        Ok(pattern_item)
    }
}

pub async fn fetch_patterns() -> Result<(), String> {
    let r_client = match RavelryClient::build().await {
        Ok(v) => v,
        Err(error) => {
            eprintln!("Failed to read file: {}", error);
            return Err("oops".to_string());
        }
    };
    // r_client.get_patterns().await?;
    // let res = r_client.get_pattern(601).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {}
}
