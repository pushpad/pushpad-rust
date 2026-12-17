mod common;

use std::time::Duration;

use common::*;
use pushpad::{
    ApiError, Client, DEFAULT_BASE_URL, Error, NotificationCreateParams, SenderCreateParams,
    StatusCode,
};
use serde_json::json;
use wiremock::matchers::{header, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn sends_the_authentication_and_default_headers() {
    let (server, client) = setup().await;

    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .and(header("Authorization", "Bearer test-auth-token"))
        .and(header("Accept", "application/json"))
        .and(header(
            "User-Agent",
            concat!("pushpad-rust/", env!("CARGO_PKG_VERSION")),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    client.projects().list().await.unwrap();
}

#[tokio::test]
async fn api_errors_expose_the_status_code_and_the_body() {
    for status in [400, 401, 402, 403, 404, 422, 429, 500, 503] {
        let (server, client) = setup().await;
        let body = format!(r#"{{"error":"error {status}"}}"#);

        api("GET", "/projects")
            .respond_with(ResponseTemplate::new(status).set_body_string(body.clone()))
            .expect(1)
            .mount(&server)
            .await;

        let err = client.projects().list().await.unwrap_err();

        assert_eq!(err.status().map(|s| s.as_u16()), Some(status));
        let Error::Api(api_err) = err else {
            panic!("expected an API error, got {err:?}");
        };
        assert_eq!(api_err.status.as_u16(), status);
        assert_eq!(api_err.body, body);
    }
}

#[tokio::test]
async fn api_errors_have_a_descriptive_message() {
    let (server, client) = setup().await;

    api("GET", "/projects")
        .respond_with(ResponseTemplate::new(401).set_body_string("Unauthorized"))
        .mount(&server)
        .await;
    api("GET", "/senders")
        .respond_with(ResponseTemplate::new(500))
        .mount(&server)
        .await;

    let err = client.projects().list().await.unwrap_err();
    assert_eq!(
        err.to_string(),
        "Pushpad API error: HTTP 401 Unauthorized: Unauthorized"
    );

    let err = client.senders().list().await.unwrap_err();
    assert_eq!(
        err.to_string(),
        "Pushpad API error: HTTP 500 Internal Server Error"
    );
}

#[tokio::test]
async fn invalid_json_returns_a_decode_error() {
    let (server, client) = setup().await;

    api("GET", "/projects")
        .respond_with(ResponseTemplate::new(200).set_body_string("not json"))
        .mount(&server)
        .await;

    let err = client.projects().list().await.unwrap_err();

    assert!(matches!(err, Error::Decode(_)), "{err:?}");
    assert_eq!(err.status(), None);
    assert!(
        err.to_string()
            .starts_with("failed to decode the response body")
    );
}

#[tokio::test]
async fn missing_required_fields_return_a_decode_error() {
    let (server, client) = setup().await;

    api("GET", "/senders/1")
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "id": 1 })))
        .mount(&server)
        .await;

    let err = client.senders().get(1).await.unwrap_err();

    assert!(matches!(err, Error::Decode(_)), "{err:?}");
}

#[tokio::test]
async fn unknown_fields_are_ignored() {
    let (server, client) = setup().await;

    let mut sender = sender_json(1);
    sender["new_field"] = json!("value");
    api("GET", "/senders/1")
        .respond_with(ResponseTemplate::new(200).set_body_json(sender))
        .mount(&server)
        .await;

    let sender = client.senders().get(1).await.unwrap();

    assert_eq!(sender.id, 1);
}

#[tokio::test]
async fn requests_time_out() {
    let server = MockServer::start().await;
    let client = Client::builder(AUTH_TOKEN)
        .base_url(server.uri())
        .timeout(Duration::from_millis(100))
        .build()
        .unwrap();

    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!([]))
                .set_delay(Duration::from_secs(2)),
        )
        .mount(&server)
        .await;

    let err = client.projects().list().await.unwrap_err();

    let Error::Http(http_err) = err else {
        panic!("expected an HTTP error, got {err:?}");
    };
    assert!(http_err.is_timeout(), "{http_err:?}");
}

#[tokio::test]
async fn network_errors_return_an_http_error() {
    // reserve a free port and close it, so that the connection is refused
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    drop(listener);
    let client = Client::builder(AUTH_TOKEN)
        .base_url(format!("http://{address}"))
        .build()
        .unwrap();

    let err = client.projects().list().await.unwrap_err();

    assert!(matches!(err, Error::Http(_)), "{err:?}");
}

#[tokio::test]
async fn uses_a_custom_http_client() {
    let server = MockServer::start().await;
    let mut headers = pushpad::reqwest::header::HeaderMap::new();
    headers.insert("X-Custom", "yes".parse().unwrap());
    let http_client = pushpad::reqwest::Client::builder()
        .default_headers(headers)
        .build()
        .unwrap();
    let client = Client::builder(AUTH_TOKEN)
        .base_url(server.uri())
        .http_client(http_client)
        .build()
        .unwrap();

    Mock::given(method("GET"))
        .and(path("/projects"))
        .and(header("X-Custom", "yes"))
        .and(header("Authorization", "Bearer test-auth-token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    client.projects().list().await.unwrap();
}

#[tokio::test]
async fn trailing_slash_in_the_base_url_is_ignored() {
    let server = MockServer::start().await;
    let client = Client::builder(AUTH_TOKEN)
        .base_url(format!("{}/api/v1/", server.uri()))
        .build()
        .unwrap();

    Mock::given(method("GET"))
        .and(path("/api/v1/senders"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    client.senders().list().await.unwrap();
    assert_eq!(client.base_url(), format!("{}/api/v1", server.uri()));
}

#[test]
fn invalid_base_url_is_rejected() {
    let err = Client::builder(AUTH_TOKEN)
        .base_url("not a url")
        .build()
        .unwrap_err();

    assert!(matches!(err, Error::InvalidBaseUrl(_)), "{err:?}");
}

#[test]
fn default_configuration() {
    let client = Client::new(AUTH_TOKEN);

    assert_eq!(client.base_url(), DEFAULT_BASE_URL);
    assert_eq!(client.base_url(), "https://pushpad.xyz/api/v1");
    assert_eq!(client.project_id(), None);

    let client = Client::builder(AUTH_TOKEN).project_id(123).build().unwrap();
    assert_eq!(client.project_id(), Some(123));
}

#[test]
fn signature_for_returns_the_hmac_sha256_of_the_uid() {
    let client = Client::new("5374d7dfeffa2b6c1b4b1a5c8b8a8f3f");

    assert_eq!(
        client.signature_for("user12345"),
        "80becc3629bb3a32cf20d1bb81523047d6319ec8d325495c46a3675c739d5ec3"
    );
    assert_eq!(
        client.signature_for(""),
        "1fcc175fe1798959ba45b28a236c9b4e0252802c248a6ada663b1670cc797d67"
    );
}

#[test]
fn debug_output_does_not_leak_secrets() {
    let builder = Client::builder("secret-token").project_id(123);
    let builder_debug = format!("{builder:?}");
    let client = builder.build().unwrap();
    let client_debug = format!("{client:?}");

    for output in [&builder_debug, &client_debug] {
        assert!(!output.contains("secret-token"), "{output}");
        assert!(output.contains("[REDACTED]"), "{output}");
        assert!(output.contains("123"), "{output}");
    }

    let params = SenderCreateParams::new()
        .name("My Sender")
        .vapid_private_key("secret-private-key")
        .vapid_public_key("public-key");
    let params_debug = format!("{params:?}");
    assert!(
        !params_debug.contains("secret-private-key"),
        "{params_debug}"
    );
    assert!(params_debug.contains("public-key"), "{params_debug}");
}

#[tokio::test]
async fn sender_debug_output_does_not_leak_the_private_key() {
    let (server, client) = setup().await;

    api("GET", "/senders/1")
        .respond_with(ResponseTemplate::new(200).set_body_json(sender_json(1)))
        .mount(&server)
        .await;

    let sender = client.senders().get(1).await.unwrap();
    let output = format!("{sender:?}");

    assert!(!output.contains("BEGIN EC PRIVATE KEY"), "{output}");
    assert!(output.contains("BEGIN PUBLIC KEY"), "{output}");
}

#[test]
fn client_and_futures_can_be_shared_between_threads() {
    fn assert_send_sync<T: Send + Sync + 'static>() {}
    fn assert_send<T: Send>(_: &T) {}

    assert_send_sync::<Client>();
    assert_send_sync::<Error>();
    assert_send_sync::<ApiError>();

    let client = Client::new(AUTH_TOKEN);
    let params = NotificationCreateParams::new().body("Hello");
    let future = client.notifications().create(&params);
    assert_send(&future);

    // the futures borrow only the client, not the temporary resource handle
    let futures: Vec<_> = [1, 2]
        .into_iter()
        .map(|id| client.notifications().get(id))
        .collect();
    assert_send(&futures);
}

#[test]
fn error_status_helper() {
    let err = Error::MissingProjectId;
    assert_eq!(err.status(), None);
    assert!(err.to_string().contains("project ID is required"));

    let err = Error::UnexpectedResponse("missing header".into());
    assert_eq!(err.status(), None);
    assert_eq!(err.to_string(), "unexpected response: missing header");

    let _: Option<StatusCode> = err.status();
}
