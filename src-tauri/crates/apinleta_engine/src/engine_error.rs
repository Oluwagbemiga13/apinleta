use thiserror::Error;

#[derive(Error, Debug)]
pub enum EngineError {
    #[error("http request failed")]
    Http(#[from] reqwest::Error),

    #[error("invalid header name")]
    HeaderName(#[from] reqwest::header::InvalidHeaderName),

    #[error("invalid header value")]
    HeaderValue(#[from] reqwest::header::InvalidHeaderValue),
    

}