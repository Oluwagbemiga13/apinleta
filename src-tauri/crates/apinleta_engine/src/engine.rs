use crate::engine_error::EngineError;
use crate::util;
use apinleta_core::request::*;
use reqwest::header::{HeaderMap, HeaderName};
use std::collections::HashMap;
use std::str::FromStr;

pub struct HttpExecutor {
    client: reqwest::Client,
}

impl HttpExecutor {
    pub fn new() -> Self {
        HttpExecutor {
            client: reqwest::Client::new(),
        }
    }

    pub async fn execute(&self, request: &HttpRequest) -> Result<Response, EngineError> {
        println!(
            "Executing {} request to {}",
            request.method.as_str(),
            request.url
        );

        let mut header_map = HeaderMap::new();

        for (key, value) in &request.headers {
            header_map.insert(HeaderName::from_str(key)?, value.parse()?);
        }

        let mut request_builder = self
            .client
            .request(util::to_reqwest_method(&request.method), &request.url)
            .headers(header_map);

        match &request.request_body {
            Body::Json(json) => {
                request_builder = request_builder.body(json.clone());
            }
            Body::Text(text) => {
                request_builder = request_builder.body(text.clone());
            }
            Body::Raw(raw) => {
                request_builder = request_builder.body(raw.clone());
            }
            Body::Empty => {}
        }

        let response = request_builder.send().await?;

        let status_code = response.status().as_u16();

        let mut headers = HashMap::new();
        for (key, value) in response.headers() {
            headers.insert(
                key.to_string(),
                value.to_str().unwrap_or_default().to_string(),
            );
        }

        let body = match response.headers().get("Content-Type") {
            Some(content_type) => {
                let content_type_str = &content_type.to_str().unwrap_or_default().to_string();
                if content_type_str.contains("application/json") {
                    Body::Json(response.text().await?)
                } else {
                    Body::Text(response.text().await?)
                }
            }
            None => Body::Text(response.text().await?),
        };

        Ok(Response {
            status_code,
            headers,
            body,
        })
    }
}
