use std::env;

pub struct RavelryAppVars {
    pub username: String,
    pub password: String,
}

impl RavelryAppVars {
    fn build() -> Result<RavelryAppVars, std::env::VarError> {
        let username = env::var("APP_USERNAME")?;
        let password = env::var("APP_PASSWORD")?;

        Ok(RavelryAppVars { username, password })
    }
}

pub fn fetch_patterns() -> Result<(), String> {
    let vars = match RavelryAppVars::build() {
        Ok(v) => v,
        Err(error) => {
            eprintln!("Failed to read file: {}", error);
            return Err("oops".to_string());
        }
    };
    println!("{}", vars.username);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_sensitive() {}
}
