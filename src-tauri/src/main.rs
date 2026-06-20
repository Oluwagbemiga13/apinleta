
// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use apinleta_core::request::{Body, HttpMethod, HttpRequest};
use apinleta_engine::engine::*;

#[tokio::main]
async fn main() {

    let http_executor = HttpExecutor::new();
    let get_request = HttpRequest {
        method: HttpMethod::Get,
        url: "https://jsonplaceholder.typicode.com/posts/1".to_string(),
        name: "Test GET Request".to_string(),
        headers: HashMap::new(),
        request_body: Body::Empty,
    };

    let post_request = HttpRequest {
        method: HttpMethod::Post,
        url: "https://jsonplaceholder.typicode.com/posts".to_string(),
        name: "Test POST Request".to_string(),
        headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
        request_body: Body::Json(
            serde_json::json!({
                "title": "foo",
                "body": "bar",
                "userId": 1
            })
            .to_string(),
        )
    };

    let put_request = HttpRequest {
        method: HttpMethod::Post,
        url: "https://jsonplaceholder.typicode.com/posts/1".to_string(),
        name: "Test PUT Request".to_string(),
        headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
        request_body: Body::Json(
            serde_json::json!({
                "title": "foo",
                "body": "bar",
                "userId": 1
            })
                .to_string(),
        )
    };

    let patch_request = HttpRequest {
        method: HttpMethod::Patch,
        url: "https://jsonplaceholder.typicode.com/posts/1".to_string(),
        name: "Test PATCH Request".to_string(),
        headers: HashMap::from([("Content-Type".to_string(), "application/json".to_string())]),
        request_body: Body::Json(
            serde_json::json!({
                "title": "foo",
            })
                .to_string(),
        )
    };

    let delete_request = HttpRequest {
        method: HttpMethod::Delete,
        url: "https://jsonplaceholder.typicode.com/posts/1".to_string(),
        name: "Test DELETE Request".to_string(),
        headers: HashMap::new(),
        request_body: Body::Empty,
    };




    let get_response = http_executor.execute(&get_request).await;
    println!("GET Response: {:?}", get_response);

    let post_response = http_executor.execute(&post_request).await;
    println!("POST Response: {:?}", post_response);

    let put_response = http_executor.execute(&put_request).await;
    println!("PUT Response: {:?}", put_response);

    let patch_response = http_executor.execute(&patch_request).await;
    println!("PATCH Response: {:?}", patch_response);

    let delete_response = http_executor.execute(&delete_request).await;
    println!("DELETE Response: {:?}", delete_response);


    // apinleta_lib::run();

}
