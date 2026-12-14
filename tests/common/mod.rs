//! Shared helpers for the integration tests: a mock Pushpad API server and fixtures.
#![allow(dead_code)]

use chrono::{DateTime, Utc};
use pushpad::Client;
use serde_json::{Value, json};
use wiremock::matchers::{body_json, header, method, path};
use wiremock::{Match, Mock, MockBuilder, MockServer, Request};

pub const AUTH_TOKEN: &str = "test-auth-token";
pub const PROJECT_ID: u64 = 123;

/// Starts a mock API server and returns a client configured to use it,
/// with [`PROJECT_ID`] as the default project.
pub async fn setup() -> (MockServer, Client) {
    let server = MockServer::start().await;
    let client = client_for(&server);
    (server, client)
}

/// Returns a client for the mock server, without a default project ID.
pub fn client_without_project(server: &MockServer) -> Client {
    Client::builder(AUTH_TOKEN)
        .base_url(format!("{}/api/v1", server.uri()))
        .build()
        .unwrap()
}

/// Returns a client for the mock server, with [`PROJECT_ID`] as the default project.
pub fn client_for(server: &MockServer) -> Client {
    Client::builder(AUTH_TOKEN)
        .project_id(PROJECT_ID)
        .base_url(format!("{}/api/v1", server.uri()))
        .build()
        .unwrap()
}

/// A mock for an API request without a body (GET, DELETE):
/// it also checks the authentication and `Accept` headers.
pub fn api(http_method: &str, api_path: &str) -> MockBuilder {
    Mock::given(method(http_method))
        .and(path(format!("/api/v1{api_path}")))
        .and(header(
            "Authorization",
            format!("Bearer {AUTH_TOKEN}").as_str(),
        ))
        .and(header("Accept", "application/json"))
        .and(EmptyBody)
}

/// A mock for an API request with a JSON body (POST, PATCH):
/// it also checks the authentication, `Accept` and `Content-Type` headers
/// and that the body is exactly the expected JSON.
pub fn api_with_body(http_method: &str, api_path: &str, body: Value) -> MockBuilder {
    Mock::given(method(http_method))
        .and(path(format!("/api/v1{api_path}")))
        .and(header(
            "Authorization",
            format!("Bearer {AUTH_TOKEN}").as_str(),
        ))
        .and(header("Accept", "application/json"))
        .and(header("Content-Type", "application/json"))
        .and(body_json(body))
}

/// Matches the exact list of query string pairs (decoded, in order).
pub struct QueryPairs(Vec<(String, String)>);

pub fn query_pairs(pairs: &[(&str, &str)]) -> QueryPairs {
    QueryPairs(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_owned(), (*v).to_owned()))
            .collect(),
    )
}

pub fn no_query() -> QueryPairs {
    QueryPairs(Vec::new())
}

impl Match for QueryPairs {
    fn matches(&self, request: &Request) -> bool {
        let actual: Vec<(String, String)> = request
            .url
            .query_pairs()
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        actual == self.0
    }
}

/// Matches requests without a body.
pub struct EmptyBody;

impl Match for EmptyBody {
    fn matches(&self, request: &Request) -> bool {
        request.body.is_empty()
    }
}

pub fn time(value: &str) -> DateTime<Utc> {
    value.parse().unwrap()
}

pub fn notification_json(id: u64) -> Value {
    json!({
        "id": id,
        "project_id": 123,
        "title": "Foo Bar",
        "body": "Lorem ipsum dolor sit amet, consectetur adipiscing elit.",
        "target_url": "https://example.com",
        "icon_url": "https://example.com/assets/icon.png",
        "badge_url": "https://example.com/assets/badge.png",
        "image_url": "https://example.com/assets/image.png",
        "ttl": 604800,
        "require_interaction": true,
        "silent": false,
        "urgent": true,
        "custom_data": "123",
        "actions": [
            {
                "title": "A button",
                "target_url": "https://example.com/button-link",
                "icon": "https://example.com/assets/button-icon.png",
                "action": "myActionName"
            }
        ],
        "starred": true,
        "send_at": null,
        "custom_metrics": ["metric1", "metric2"],
        "uids": ["uid0", "uid1"],
        "tags": ["tag1", "tagA && !tagB"],
        "created_at": "2016-07-06T10:58:39.192Z",
        "successfully_sent_count": 4,
        "opened_count": 1,
        "scheduled_count": 400,
        "scheduled": false,
        "cancelled": false
    })
}

pub fn subscription_json(id: u64) -> Value {
    json!({
        "id": id,
        "project_id": 123,
        "endpoint": "https://example.com/push/f7Q1Eyf7EyfAb1",
        "p256dh": "BCQVDTlYWdl05lal3lG5SKr3VxTrEWpZErbkxWrzknHrIKFwihDoZpc_2sH6Sh08h-CacUYI-H8gW4jH-uMYZQ4=",
        "auth": "cdKMlhgVeSPzCXZ3V7FtgQ==",
        "uid": "user1",
        "tags": ["tag1", "tag2"],
        "last_click_at": "2025-09-15T11:00:00.123Z",
        "created_at": "2025-09-15T10:30:00.123Z"
    })
}

pub fn project_json(id: u64) -> Value {
    json!({
        "id": id,
        "sender_id": 98765,
        "name": "My Project",
        "website": "https://example.com",
        "icon_url": "https://example.com/icon.png",
        "badge_url": "https://example.com/badge.png",
        "notifications_ttl": 604800,
        "notifications_require_interaction": false,
        "notifications_silent": true,
        "created_at": "2025-09-14T10:30:00.123Z"
    })
}

pub fn sender_json(id: u64) -> Value {
    json!({
        "id": id,
        "name": "My Sender",
        "vapid_private_key": "-----BEGIN EC PRIVATE KEY----- ...",
        "vapid_public_key": "-----BEGIN PUBLIC KEY----- ...",
        "created_at": "2025-09-13T10:30:00.123Z"
    })
}
