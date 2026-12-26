use reqwest::StatusCode;

pub fn e_fn<T: ToString>(value: T) -> String {
    value.to_string()
}

pub fn e_status_fn<T: ToString>(value: T) -> StatusCode {
    println!("{}", value.to_string());
    StatusCode::INTERNAL_SERVER_ERROR
}
