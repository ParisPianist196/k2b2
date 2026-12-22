use reqwest::Client;
use std::env;

pub struct RavelryClient {
    pub username: String,
    pub password: String,
    pub client: Client,
}

impl RavelryClient {
    pub const BASE_URL: &'static str = "https://api.ravelry.com";
    pub const PATTERN_ENDPOINT: &'static str = "/patterns.json";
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
        })
    }

    async fn get_patterns(self) -> Result<(), String> {
        let res = self
            .client
            .post("http://httpbin.org/post")
            .body("the exact body that is sent")
            .send()
            .await;
        println!("{}", res.unwrap().text().await.unwrap());
        Ok(())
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
    r_client.get_patterns().await;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {}
}
