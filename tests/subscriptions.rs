mod common;

use common::*;
use pushpad::{
    Error, StatusCode, Subscription, SubscriptionCountParams, SubscriptionCreateParams,
    SubscriptionListParams, SubscriptionUpdateParams,
};
use serde_json::json;
use wiremock::ResponseTemplate;

fn assert_subscription_fixture(s: &Subscription, id: u64) {
    assert_eq!(s.id, id);
    assert_eq!(s.project_id, 123);
    assert_eq!(s.endpoint, "https://example.com/push/f7Q1Eyf7EyfAb1");
    assert_eq!(
        s.p256dh.as_deref(),
        Some(
            "BCQVDTlYWdl05lal3lG5SKr3VxTrEWpZErbkxWrzknHrIKFwihDoZpc_2sH6Sh08h-CacUYI-H8gW4jH-uMYZQ4="
        )
    );
    assert_eq!(s.auth.as_deref(), Some("cdKMlhgVeSPzCXZ3V7FtgQ=="));
    assert_eq!(s.uid.as_deref(), Some("user1"));
    assert_eq!(s.tags, vec!["tag1", "tag2"]);
    assert_eq!(s.last_click_at, Some(time("2025-09-15T11:00:00.123Z")));
    assert_eq!(s.created_at, time("2025-09-15T10:30:00.123Z"));
}

#[tokio::test]
async fn create_sends_all_the_fields() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/123/subscriptions",
        json!({
            "endpoint": "https://example.com/push/f7Q1Eyf7EyfAb1",
            "p256dh": "BCQVDTlYWdl05lal3lG5SKr3VxTrEWpZErbkxWrzknHrIKFwihDoZpc_2sH6Sh08h-CacUYI-H8gW4jH-uMYZQ4=",
            "auth": "cdKMlhgVeSPzCXZ3V7FtgQ==",
            "uid": "user1",
            "tags": ["tag1", "tag2"]
        }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(subscription_json(12345)))
    .expect(1)
    .mount(&server)
    .await;

    let params = SubscriptionCreateParams::new("https://example.com/push/f7Q1Eyf7EyfAb1")
        .p256dh("BCQVDTlYWdl05lal3lG5SKr3VxTrEWpZErbkxWrzknHrIKFwihDoZpc_2sH6Sh08h-CacUYI-H8gW4jH-uMYZQ4=")
        .auth("cdKMlhgVeSPzCXZ3V7FtgQ==")
        .uid("user1")
        .tags(["tag1", "tag2"]);
    let subscription = client.subscriptions().create(&params).await.unwrap();

    assert_subscription_fixture(&subscription, 12345);
}

#[tokio::test]
async fn create_with_only_the_endpoint() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/123/subscriptions",
        json!({ "endpoint": "https://example.com/push/abc" }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(json!({
        "id": 1,
        "project_id": 123,
        "endpoint": "https://example.com/push/abc",
        "p256dh": null,
        "auth": null,
        "uid": null,
        "tags": [],
        "last_click_at": null,
        "created_at": "2025-09-15T10:30:00.123Z"
    })))
    .expect(1)
    .mount(&server)
    .await;

    let subscription = client
        .subscriptions()
        .create(&SubscriptionCreateParams::new(
            "https://example.com/push/abc",
        ))
        .await
        .unwrap();

    assert_eq!(subscription.id, 1);
    assert_eq!(subscription.p256dh, None);
    assert_eq!(subscription.auth, None);
    assert_eq!(subscription.uid, None);
    assert!(subscription.tags.is_empty());
    assert_eq!(subscription.last_click_at, None);
}

#[tokio::test]
async fn create_returns_validation_errors() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects/123/subscriptions",
        json!({ "endpoint": "invalid" }),
    )
    .respond_with(ResponseTemplate::new(422).set_body_string(r#"{"error":"invalid endpoint"}"#))
    .expect(1)
    .mount(&server)
    .await;

    let err = client
        .subscriptions()
        .create(&SubscriptionCreateParams::new("invalid"))
        .await
        .unwrap_err();

    assert_eq!(err.status(), Some(StatusCode::UNPROCESSABLE_ENTITY));
}

#[tokio::test]
async fn list_without_params_sends_no_query() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/subscriptions")
        .and(no_query())
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Total-Count", "2")
                .set_body_json(json!([subscription_json(1), subscription_json(2)])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let subscriptions = client
        .subscriptions()
        .list(&SubscriptionListParams::new())
        .await
        .unwrap();

    assert_eq!(subscriptions.len(), 2);
    assert_subscription_fixture(&subscriptions[0], 1);
    assert_subscription_fixture(&subscriptions[1], 2);
}

#[tokio::test]
async fn list_with_pagination_and_filters() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/subscriptions")
        .and(query_pairs(&[
            ("page", "2"),
            ("per_page", "100"),
            ("uids[]", "user1"),
            ("uids[]", "user2"),
            ("tags[]", "sports && travel"),
            ("tags[]", "!optout"),
        ]))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([subscription_json(1)])))
        .expect(1)
        .mount(&server)
        .await;

    let params = SubscriptionListParams::new()
        .page(2)
        .per_page(100)
        .uids(["user1", "user2"])
        .tags(["sports && travel", "!optout"]);
    let subscriptions = client.subscriptions().list(&params).await.unwrap();

    assert_eq!(subscriptions.len(), 1);
}

#[tokio::test]
async fn list_for_another_project() {
    let (server, client) = setup().await;

    api("GET", "/projects/456/subscriptions")
        .and(query_pairs(&[("uids[]", "user1")]))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let subscriptions = client
        .subscriptions()
        .for_project(456)
        .list(&SubscriptionListParams::new().uids(["user1"]))
        .await
        .unwrap();

    assert!(subscriptions.is_empty());
}

#[tokio::test]
async fn count_returns_the_total_count() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/subscriptions")
        .and(query_pairs(&[("per_page", "1")]))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Total-Count", "100")
                .set_body_json(json!([subscription_json(1)])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let count = client
        .subscriptions()
        .count(&SubscriptionCountParams::new())
        .await
        .unwrap();

    assert_eq!(count, 100);
}

#[tokio::test]
async fn count_with_filters() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/subscriptions")
        .and(query_pairs(&[
            ("uids[]", "user1"),
            ("tags[]", "sports && travel"),
            ("per_page", "1"),
        ]))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Total-Count", "1")
                .set_body_json(json!([subscription_json(1)])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let params = SubscriptionCountParams::new()
        .uids(["user1"])
        .tags(["sports && travel"]);
    let count = client.subscriptions().count(&params).await.unwrap();

    assert_eq!(count, 1);
}

#[tokio::test]
async fn count_for_another_project() {
    let (server, client) = setup().await;

    api("GET", "/projects/456/subscriptions")
        .and(query_pairs(&[("per_page", "1")]))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Total-Count", "0")
                .set_body_json(json!([])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let count = client
        .subscriptions()
        .for_project(456)
        .count(&SubscriptionCountParams::default())
        .await
        .unwrap();

    assert_eq!(count, 0);
}

#[tokio::test]
async fn count_without_total_count_header_returns_an_error() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/subscriptions")
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
        .expect(1)
        .mount(&server)
        .await;

    let err = client
        .subscriptions()
        .count(&SubscriptionCountParams::new())
        .await
        .unwrap_err();

    assert!(matches!(err, Error::UnexpectedResponse(_)), "{err:?}");
}

#[tokio::test]
async fn count_with_invalid_total_count_header_returns_an_error() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/subscriptions")
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("X-Total-Count", "many")
                .set_body_json(json!([])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let err = client
        .subscriptions()
        .count(&SubscriptionCountParams::new())
        .await
        .unwrap_err();

    assert!(matches!(err, Error::UnexpectedResponse(_)), "{err:?}");
}

#[tokio::test]
async fn get_returns_the_subscription() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/subscriptions/12345")
        .and(no_query())
        .respond_with(ResponseTemplate::new(200).set_body_json(subscription_json(12345)))
        .expect(1)
        .mount(&server)
        .await;

    let subscription = client.subscriptions().get(12345).await.unwrap();

    assert_subscription_fixture(&subscription, 12345);
}

#[tokio::test]
async fn get_returns_not_found() {
    let (server, client) = setup().await;

    api("GET", "/projects/123/subscriptions/999")
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;

    let err = client.subscriptions().get(999).await.unwrap_err();

    assert_eq!(err.status(), Some(StatusCode::NOT_FOUND));
}

#[tokio::test]
async fn update_sends_the_uid_and_tags() {
    let (server, client) = setup().await;

    api_with_body(
        "PATCH",
        "/projects/123/subscriptions/12345",
        json!({ "uid": "myuser1", "tags": ["tag1", "tag2", "another_tag"] }),
    )
    .respond_with(ResponseTemplate::new(200).set_body_json(subscription_json(12345)))
    .expect(1)
    .mount(&server)
    .await;

    let params =
        SubscriptionUpdateParams::new()
            .uid("myuser1")
            .tags(["tag1", "tag2", "another_tag"]);
    let subscription = client.subscriptions().update(12345, &params).await.unwrap();

    assert_subscription_fixture(&subscription, 12345);
}

#[tokio::test]
async fn update_sends_only_the_fields_that_are_set() {
    let (server, client) = setup().await;

    api_with_body(
        "PATCH",
        "/projects/123/subscriptions/12345",
        json!({ "tags": [] }),
    )
    .respond_with(ResponseTemplate::new(200).set_body_json(subscription_json(12345)))
    .expect(1)
    .mount(&server)
    .await;

    client
        .subscriptions()
        .update(
            12345,
            &SubscriptionUpdateParams::new().tags(Vec::<String>::new()),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_deletes_the_subscription() {
    let (server, client) = setup().await;

    api("DELETE", "/projects/123/subscriptions/12345")
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    client.subscriptions().delete(12345).await.unwrap();
}

#[tokio::test]
async fn get_update_and_delete_for_another_project() {
    let (server, client) = setup().await;

    api("GET", "/projects/456/subscriptions/1")
        .respond_with(ResponseTemplate::new(200).set_body_json(subscription_json(1)))
        .expect(1)
        .mount(&server)
        .await;
    api_with_body(
        "PATCH",
        "/projects/456/subscriptions/1",
        json!({ "uid": "user2" }),
    )
    .respond_with(ResponseTemplate::new(200).set_body_json(subscription_json(1)))
    .expect(1)
    .mount(&server)
    .await;
    api("DELETE", "/projects/456/subscriptions/1")
        .respond_with(ResponseTemplate::new(204))
        .expect(1)
        .mount(&server)
        .await;

    let subscriptions = client.subscriptions().for_project(456);
    subscriptions.get(1).await.unwrap();
    subscriptions
        .update(1, &SubscriptionUpdateParams::new().uid("user2"))
        .await
        .unwrap();
    subscriptions.delete(1).await.unwrap();
}

#[tokio::test]
async fn all_methods_require_a_project_id() {
    let server = wiremock::MockServer::start().await;
    let client = client_without_project(&server);
    let subscriptions = client.subscriptions();

    let errors = [
        subscriptions
            .create(&SubscriptionCreateParams::new(
                "https://example.com/push/abc",
            ))
            .await
            .unwrap_err(),
        subscriptions
            .list(&SubscriptionListParams::new())
            .await
            .unwrap_err(),
        subscriptions
            .count(&SubscriptionCountParams::new())
            .await
            .unwrap_err(),
        subscriptions.get(1).await.unwrap_err(),
        subscriptions
            .update(1, &SubscriptionUpdateParams::new().uid("user1"))
            .await
            .unwrap_err(),
        subscriptions.delete(1).await.unwrap_err(),
    ];

    for err in errors {
        assert!(matches!(err, Error::MissingProjectId), "{err:?}");
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}
