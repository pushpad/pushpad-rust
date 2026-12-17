mod common;

use common::*;
use pushpad::{Sender, SenderCreateParams, SenderUpdateParams, StatusCode};
use serde_json::json;
use wiremock::ResponseTemplate;

fn assert_sender_fixture(s: &Sender, id: u64) {
    assert_eq!(s.id, id);
    assert_eq!(s.name, "My Sender");
    assert_eq!(s.vapid_private_key, "-----BEGIN EC PRIVATE KEY----- ...");
    assert_eq!(s.vapid_public_key, "-----BEGIN PUBLIC KEY----- ...");
    assert_eq!(s.created_at, time("2025-09-13T10:30:00.123Z"));
}

#[tokio::test]
async fn create_with_existing_vapid_keys() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/senders",
        json!({
            "name": "My Sender",
            "vapid_private_key": "-----BEGIN EC PRIVATE KEY----- ...",
            "vapid_public_key": "-----BEGIN PUBLIC KEY----- ..."
        }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(sender_json(12345)))
    .expect(1)
    .mount(&server)
    .await;

    let params = SenderCreateParams::new()
        .name("My Sender")
        .vapid_private_key("-----BEGIN EC PRIVATE KEY----- ...")
        .vapid_public_key("-----BEGIN PUBLIC KEY----- ...");
    let sender = client.senders().create(&params).await.unwrap();

    assert_sender_fixture(&sender, 12345);
}

#[tokio::test]
async fn create_with_only_the_name() {
    let (server, client) = setup().await;

    api_with_body("POST", "/senders", json!({ "name": "My Sender" }))
        .respond_with(ResponseTemplate::new(201).set_body_json(sender_json(12345)))
        .expect(1)
        .mount(&server)
        .await;

    let sender = client
        .senders()
        .create(&SenderCreateParams::new().name("My Sender"))
        .await
        .unwrap();

    assert_sender_fixture(&sender, 12345);
}

#[tokio::test]
async fn create_returns_validation_errors() {
    let (server, client) = setup().await;

    api_with_body("POST", "/senders", json!({}))
        .respond_with(ResponseTemplate::new(422))
        .expect(1)
        .mount(&server)
        .await;

    let err = client
        .senders()
        .create(&SenderCreateParams::new())
        .await
        .unwrap_err();

    assert_eq!(err.status(), Some(StatusCode::UNPROCESSABLE_ENTITY));
}

#[tokio::test]
async fn list_returns_all_the_senders() {
    let (server, client) = setup().await;

    api("GET", "/senders")
        .and(no_query())
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!([sender_json(1), sender_json(2)])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let senders = client.senders().list().await.unwrap();

    assert_eq!(senders.len(), 2);
    assert_sender_fixture(&senders[0], 1);
    assert_sender_fixture(&senders[1], 2);
}

#[tokio::test]
async fn get_returns_the_sender() {
    let (server, client) = setup().await;

    api("GET", "/senders/12345")
        .and(no_query())
        .respond_with(ResponseTemplate::new(200).set_body_json(sender_json(12345)))
        .expect(1)
        .mount(&server)
        .await;

    let sender = client.senders().get(12345).await.unwrap();

    assert_sender_fixture(&sender, 12345);
}

#[tokio::test]
async fn get_returns_not_found() {
    let (server, client) = setup().await;

    api("GET", "/senders/999")
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;

    let err = client.senders().get(999).await.unwrap_err();

    assert_eq!(err.status(), Some(StatusCode::NOT_FOUND));
}

#[tokio::test]
async fn update_sends_the_name() {
    let (server, client) = setup().await;

    api_with_body(
        "PATCH",
        "/senders/12345",
        json!({ "name": "The New Sender Name" }),
    )
    .respond_with(ResponseTemplate::new(200).set_body_json(sender_json(12345)))
    .expect(1)
    .mount(&server)
    .await;

    let sender = client
        .senders()
        .update(
            12345,
            &SenderUpdateParams::new().name("The New Sender Name"),
        )
        .await
        .unwrap();

    assert_sender_fixture(&sender, 12345);
}

#[tokio::test]
async fn delete_deletes_the_sender() {
    let (server, client) = setup().await;

    api("DELETE", "/senders/12345")
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    client.senders().delete(12345).await.unwrap();
}

#[tokio::test]
async fn delete_returns_an_error_if_the_sender_has_projects() {
    let (server, client) = setup().await;

    api("DELETE", "/senders/12345")
        .respond_with(ResponseTemplate::new(403))
        .expect(1)
        .mount(&server)
        .await;

    let err = client.senders().delete(12345).await.unwrap_err();

    assert_eq!(err.status(), Some(StatusCode::FORBIDDEN));
}
