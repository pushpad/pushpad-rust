mod common;

use common::*;
use pushpad::{
    Error, Notification, NotificationAction, NotificationCreateParams, NotificationListParams,
    StatusCode,
};
use serde_json::json;
use wiremock::ResponseTemplate;

fn assert_notification_fixture(n: &Notification, id: u64) {
    assert_eq!(n.id, id);
    assert_eq!(n.project_id, 123);
    assert_eq!(n.title, "Foo Bar");
    assert_eq!(
        n.body,
        "Lorem ipsum dolor sit amet, consectetur adipiscing elit."
    );
    assert_eq!(n.target_url, "https://example.com");
    assert_eq!(
        n.icon_url.as_deref(),
        Some("https://example.com/assets/icon.png")
    );
    assert_eq!(
        n.badge_url.as_deref(),
        Some("https://example.com/assets/badge.png")
    );
    assert_eq!(
        n.image_url.as_deref(),
        Some("https://example.com/assets/image.png")
    );
    assert_eq!(n.ttl, 604800);
    assert!(n.require_interaction);
    assert!(!n.silent);
    assert!(n.urgent);
    assert_eq!(n.custom_data.as_deref(), Some("123"));
    assert_eq!(
        n.actions,
        vec![
            NotificationAction::new()
                .title("A button")
                .target_url("https://example.com/button-link")
                .icon("https://example.com/assets/button-icon.png")
                .action("myActionName")
        ]
    );
    assert!(n.starred);
    assert_eq!(n.send_at, None);
    assert_eq!(n.custom_metrics, vec!["metric1", "metric2"]);
    assert_eq!(n.uids, Some(vec!["uid0".to_owned(), "uid1".to_owned()]));
    assert_eq!(
        n.tags,
        Some(vec!["tag1".to_owned(), "tagA && !tagB".to_owned()])
    );
    assert_eq!(n.created_at, time("2016-07-06T10:58:39.192Z"));
    assert_eq!(n.successfully_sent_count, 4);
    assert_eq!(n.opened_count, 1);
    assert_eq!(n.scheduled_count, 400);
    assert!(!n.scheduled);
    assert!(!n.cancelled);
}

#[tokio::test]
async fn create_sends_all_the_fields() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/123/notifications",
        json!({
            "body": "Hello world!",
            "title": "Website Name",
            "target_url": "https://example.com",
            "icon_url": "https://example.com/assets/icon.png",
            "badge_url": "https://example.com/assets/badge.png",
            "image_url": "https://example.com/assets/image.png",
            "ttl": 604800,
            "require_interaction": true,
            "silent": false,
            "urgent": false,
            "custom_data": "123",
            "actions": [
                {
                    "title": "My Button 1",
                    "target_url": "https://example.com/button-link",
                    "icon": "https://example.com/assets/button-icon.png",
                    "action": "myActionName"
                },
                { "title": "My Button 2" }
            ],
            "starred": true,
            "send_at": "2026-12-25T00:00:00Z",
            "custom_metrics": ["examples", "another_metric"],
            "uids": ["user1", "user2"],
            "tags": ["tag1 && tag2", "tag3"]
        }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(json!({
        "id": 123456789,
        "scheduled": 9876,
        "uids": ["user1"]
    })))
    .expect(1)
    .mount(&server)
    .await;

    let params = NotificationCreateParams::new()
        .body("Hello world!")
        .title("Website Name")
        .target_url("https://example.com")
        .icon_url("https://example.com/assets/icon.png")
        .badge_url("https://example.com/assets/badge.png")
        .image_url("https://example.com/assets/image.png")
        .ttl(604800)
        .require_interaction(true)
        .silent(false)
        .urgent(false)
        .custom_data("123")
        .actions([
            NotificationAction::new()
                .title("My Button 1")
                .target_url("https://example.com/button-link")
                .icon("https://example.com/assets/button-icon.png")
                .action("myActionName"),
            NotificationAction::new().title("My Button 2"),
        ])
        .starred(true)
        .send_at(time("2026-12-25T00:00:00Z"))
        .custom_metrics(["examples", "another_metric"])
        .uids(["user1", "user2"])
        .tags(["tag1 && tag2", "tag3"]);

    let res = client.notifications().create(&params).await.unwrap();

    assert_eq!(res.id, 123456789);
    assert_eq!(res.scheduled, Some(9876));
    assert_eq!(res.uids, Some(vec!["user1".to_owned()]));
    assert_eq!(res.send_at, None);
}

#[tokio::test]
async fn create_with_only_the_body() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/123/notifications",
        json!({ "body": "Hello" }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "id": 1, "scheduled": 5 })))
    .expect(1)
    .mount(&server)
    .await;

    let res = client
        .notifications()
        .create(&NotificationCreateParams::new().body("Hello"))
        .await
        .unwrap();

    assert_eq!(res.id, 1);
    assert_eq!(res.scheduled, Some(5));
    assert_eq!(res.uids, None);
    assert_eq!(res.send_at, None);
}

#[tokio::test]
async fn create_with_struct_literal_params() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/123/notifications",
        json!({ "body": "Hello", "title": "Title", "ttl": 60 }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "id": 2, "scheduled": 0 })))
    .expect(1)
    .mount(&server)
    .await;

    let params = NotificationCreateParams {
        body: Some("Hello".into()),
        title: Some("Title".into()),
        ttl: Some(60),
        ..Default::default()
    };
    let res = client.notifications().create(&params).await.unwrap();

    assert_eq!(res.id, 2);
}

#[tokio::test]
async fn create_with_empty_uids_sends_an_empty_array() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/123/notifications",
        json!({ "body": "Hello", "uids": [] }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(json!({
        "id": 3,
        "scheduled": 0,
        "uids": []
    })))
    .expect(1)
    .mount(&server)
    .await;

    let res = client
        .notifications()
        .create(
            &NotificationCreateParams::new()
                .body("Hello")
                .uids(Vec::<String>::new()),
        )
        .await
        .unwrap();

    assert_eq!(res.uids, Some(vec![]));
}

#[tokio::test]
async fn create_scheduled_notification() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/123/notifications",
        json!({
            "body": "This notification will be sent after 60 seconds",
            "send_at": "2016-07-06T10:09:00.123Z"
        }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(json!({
        "id": 4,
        "send_at": "2016-07-06T10:09:00.123Z"
    })))
    .expect(1)
    .mount(&server)
    .await;

    let send_at = time("2016-07-06T10:09:00.123Z");
    let res = client
        .notifications()
        .create(
            &NotificationCreateParams::new()
                .body("This notification will be sent after 60 seconds")
                .send_at(send_at),
        )
        .await
        .unwrap();

    assert_eq!(res.id, 4);
    assert_eq!(res.scheduled, None);
    assert_eq!(res.uids, None);
    assert_eq!(res.send_at, Some(send_at));
}

#[tokio::test]
async fn send_is_an_alias_of_create() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/123/notifications",
        json!({ "body": "Hello" }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "id": 5, "scheduled": 1 })))
    .expect(1)
    .mount(&server)
    .await;

    let res = client
        .notifications()
        .send(&NotificationCreateParams::new().body("Hello"))
        .await
        .unwrap();

    assert_eq!(res.id, 5);
}

#[tokio::test]
async fn create_for_another_project() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/456/notifications",
        json!({ "body": "Hello" }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(json!({ "id": 6, "scheduled": 1 })))
    .expect(1)
    .mount(&server)
    .await;

    let res = client
        .notifications()
        .for_project(456)
        .create(&NotificationCreateParams::new().body("Hello"))
        .await
        .unwrap();

    assert_eq!(res.id, 6);
}

#[tokio::test]
async fn create_without_project_id_returns_an_error() {
    let server = wiremock::MockServer::start().await;
    let client = client_without_project(&server);

    let err = client
        .notifications()
        .create(&NotificationCreateParams::new().body("Hello"))
        .await
        .unwrap_err();

    assert!(matches!(err, Error::MissingProjectId), "{err:?}");
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn create_returns_validation_errors() {
    let (server, client) = setup().await;

    api_with_body("POST", "/projects/123/notifications", json!({}))
        .respond_with(
            ResponseTemplate::new(422)
                .set_body_json(json!({ "errors": { "body": ["can't be blank"] } })),
        )
        .expect(1)
        .mount(&server)
        .await;

    let err = client
        .notifications()
        .create(&NotificationCreateParams::new())
        .await
        .unwrap_err();

    let Error::Api(api_err) = err else {
        panic!("expected an API error, got {err:?}");
    };
    assert_eq!(api_err.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(api_err.body, r#"{"errors":{"body":["can't be blank"]}}"#);
}

#[tokio::test]
async fn list_returns_the_notifications() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/notifications")
        .and(query_pairs(&[("page", "2")]))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!([notification_json(42), notification_json(43)])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let notifications = client
        .notifications()
        .list(&NotificationListParams::new().page(2))
        .await
        .unwrap();

    assert_eq!(notifications.len(), 2);
    assert_notification_fixture(&notifications[0], 42);
    assert_notification_fixture(&notifications[1], 43);
}

#[tokio::test]
async fn list_without_params_sends_no_query() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/notifications")
        .and(no_query())
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let notifications = client
        .notifications()
        .list(&Default::default())
        .await
        .unwrap();

    assert!(notifications.is_empty());
}

#[tokio::test]
async fn list_for_another_project() {
    let (server, client) = setup().await;

    api("GET", "/projects/456/notifications")
        .and(query_pairs(&[("page", "1")]))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([notification_json(42)])))
        .expect(1)
        .mount(&server)
        .await;

    let notifications = client
        .notifications()
        .for_project(456)
        .list(&NotificationListParams { page: Some(1) })
        .await
        .unwrap();

    assert_eq!(notifications.len(), 1);
}

#[tokio::test]
async fn list_without_project_id_returns_an_error() {
    let server = wiremock::MockServer::start().await;
    let client = client_without_project(&server);

    let err = client
        .notifications()
        .list(&NotificationListParams::new())
        .await
        .unwrap_err();

    assert!(matches!(err, Error::MissingProjectId), "{err:?}");
}

#[tokio::test]
async fn get_returns_the_notification() {
    let (server, client) = setup().await;

    api("GET", "/notifications/42")
        .and(no_query())
        .respond_with(ResponseTemplate::new(200).set_body_json(notification_json(42)))
        .expect(1)
        .mount(&server)
        .await;

    let notification = client.notifications().get(42).await.unwrap();

    assert_notification_fixture(&notification, 42);
}

#[tokio::test]
async fn get_does_not_require_a_project_id() {
    let server = wiremock::MockServer::start().await;
    let client = client_without_project(&server);

    api("GET", "/notifications/42")
        .respond_with(ResponseTemplate::new(200).set_body_json(notification_json(42)))
        .expect(1)
        .mount(&server)
        .await;

    let notification = client.notifications().get(42).await.unwrap();

    assert_eq!(notification.id, 42);
}

#[tokio::test]
async fn get_handles_null_and_missing_optional_fields() {
    let (server, client) = setup().await;

    api("GET", "/notifications/42")
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "id": 42,
            "project_id": 123,
            "title": "Foo Bar",
            "body": "Lorem ipsum",
            "target_url": "https://example.com",
            "icon_url": null,
            "badge_url": null,
            "image_url": null,
            "ttl": 604800,
            "require_interaction": false,
            "silent": false,
            "urgent": false,
            "custom_data": null,
            "starred": false,
            "send_at": "2016-07-06T10:09:00.000Z",
            "uids": null,
            "tags": null,
            "created_at": "2016-07-06T10:58:39.192Z",
            "scheduled": true
        })))
        .expect(1)
        .mount(&server)
        .await;

    let n = client.notifications().get(42).await.unwrap();

    assert_eq!(n.icon_url, None);
    assert_eq!(n.badge_url, None);
    assert_eq!(n.image_url, None);
    assert_eq!(n.custom_data, None);
    assert!(n.actions.is_empty());
    assert!(n.custom_metrics.is_empty());
    assert_eq!(n.uids, None);
    assert_eq!(n.tags, None);
    assert_eq!(n.send_at, Some(time("2016-07-06T10:09:00Z")));
    assert_eq!(n.successfully_sent_count, 0);
    assert_eq!(n.opened_count, 0);
    assert_eq!(n.scheduled_count, 0);
    assert!(n.scheduled);
    assert!(!n.cancelled);
}

#[tokio::test]
async fn get_returns_not_found() {
    let (server, client) = setup().await;

    api("GET", "/notifications/999")
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;

    let err = client.notifications().get(999).await.unwrap_err();

    assert_eq!(err.status(), Some(StatusCode::NOT_FOUND));
    assert!(matches!(err, Error::Api(_)), "{err:?}");
}

#[tokio::test]
async fn cancel_deletes_the_scheduled_notification() {
    let (server, client) = setup().await;

    api("DELETE", "/notifications/42/cancel")
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    client.notifications().cancel(42).await.unwrap();
}

#[tokio::test]
async fn cancel_returns_an_error_if_the_notification_cannot_be_cancelled() {
    let (server, client) = setup().await;

    api("DELETE", "/notifications/42/cancel")
        .respond_with(ResponseTemplate::new(422).set_body_string("already sent"))
        .expect(1)
        .mount(&server)
        .await;

    let err = client.notifications().cancel(42).await.unwrap_err();

    let Error::Api(api_err) = err else {
        panic!("expected an API error, got {err:?}");
    };
    assert_eq!(api_err.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(api_err.body, "already sent");
}
