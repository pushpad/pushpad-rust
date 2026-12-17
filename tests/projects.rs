mod common;

use common::*;
use pushpad::{Project, ProjectCreateParams, ProjectUpdateParams, StatusCode};
use serde_json::json;
use wiremock::ResponseTemplate;

fn assert_project_fixture(p: &Project, id: u64) {
    assert_eq!(p.id, id);
    assert_eq!(p.sender_id, 98765);
    assert_eq!(p.name, "My Project");
    assert_eq!(p.website, "https://example.com");
    assert_eq!(p.icon_url.as_deref(), Some("https://example.com/icon.png"));
    assert_eq!(
        p.badge_url.as_deref(),
        Some("https://example.com/badge.png")
    );
    assert_eq!(p.notifications_ttl, 604800);
    assert!(!p.notifications_require_interaction);
    assert!(p.notifications_silent);
    assert_eq!(p.created_at, time("2025-09-14T10:30:00.123Z"));
}

#[tokio::test]
async fn create_sends_all_the_fields() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects",
        json!({
            "sender_id": 98765,
            "name": "My Project",
            "website": "https://example.com",
            "icon_url": "https://example.com/icon.png",
            "badge_url": "https://example.com/badge.png",
            "notifications_ttl": 604800,
            "notifications_require_interaction": false,
            "notifications_silent": true
        }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(project_json(12345)))
    .expect(1)
    .mount(&server)
    .await;

    let params = ProjectCreateParams::new()
        .sender_id(98765)
        .name("My Project")
        .website("https://example.com")
        .icon_url("https://example.com/icon.png")
        .badge_url("https://example.com/badge.png")
        .notifications_ttl(604800)
        .notifications_require_interaction(false)
        .notifications_silent(true);
    let project = client.projects().create(&params).await.unwrap();

    assert_project_fixture(&project, 12345);
}

#[tokio::test]
async fn create_with_only_the_required_fields() {
    let (server, client) = setup().await;

    api_with_body(
        "POST",
        "/projects",
        json!({
            "sender_id": 98765,
            "name": "My Project",
            "website": "https://example.com"
        }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(json!({
        "id": 1,
        "sender_id": 98765,
        "name": "My Project",
        "website": "https://example.com",
        "icon_url": null,
        "badge_url": null,
        "notifications_ttl": 604800,
        "notifications_require_interaction": false,
        "notifications_silent": false,
        "created_at": "2025-09-14T10:30:00.123Z"
    })))
    .expect(1)
    .mount(&server)
    .await;

    let project = client
        .projects()
        .create(
            &ProjectCreateParams::new()
                .sender_id(98765)
                .name("My Project")
                .website("https://example.com"),
        )
        .await
        .unwrap();

    assert_eq!(project.id, 1);
    assert_eq!(project.icon_url, None);
    assert_eq!(project.badge_url, None);
}

#[tokio::test]
async fn create_does_not_require_a_project_id() {
    let server = wiremock::MockServer::start().await;
    let client = client_without_project(&server);

    api_with_body(
        "POST",
        "/projects",
        json!({ "sender_id": 1, "name": "A", "website": "https://a.example.com" }),
    )
    .respond_with(ResponseTemplate::new(201).set_body_json(project_json(1)))
    .expect(1)
    .mount(&server)
    .await;

    client
        .projects()
        .create(
            &ProjectCreateParams::new()
                .sender_id(1)
                .name("A")
                .website("https://a.example.com"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn list_returns_all_the_projects() {
    let (server, client) = setup().await;

    api("GET", "/projects")
        .and(no_query())
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!([project_json(1), project_json(2)])),
        )
        .expect(1)
        .mount(&server)
        .await;

    let projects = client.projects().list().await.unwrap();

    assert_eq!(projects.len(), 2);
    assert_project_fixture(&projects[0], 1);
    assert_project_fixture(&projects[1], 2);
}

#[tokio::test]
async fn get_returns_the_project() {
    let (server, client) = setup().await;

    api("GET", "/projects/12345")
        .and(no_query())
        .respond_with(ResponseTemplate::new(200).set_body_json(project_json(12345)))
        .expect(1)
        .mount(&server)
        .await;

    let project = client.projects().get(12345).await.unwrap();

    assert_project_fixture(&project, 12345);
}

#[tokio::test]
async fn get_returns_not_found() {
    let (server, client) = setup().await;

    api("GET", "/projects/999")
        .respond_with(ResponseTemplate::new(404))
        .expect(1)
        .mount(&server)
        .await;

    let err = client.projects().get(999).await.unwrap_err();

    assert_eq!(err.status(), Some(StatusCode::NOT_FOUND));
}

#[tokio::test]
async fn update_sends_all_the_fields() {
    let (server, client) = setup().await;

    api_with_body(
        "PATCH",
        "/projects/12345",
        json!({
            "name": "The New Project Name",
            "website": "https://example.com",
            "icon_url": "https://example.com/icon.png",
            "badge_url": "https://example.com/badge.png",
            "notifications_ttl": 3600,
            "notifications_require_interaction": true,
            "notifications_silent": true
        }),
    )
    .respond_with(ResponseTemplate::new(200).set_body_json(project_json(12345)))
    .expect(1)
    .mount(&server)
    .await;

    let params = ProjectUpdateParams::new()
        .name("The New Project Name")
        .website("https://example.com")
        .icon_url("https://example.com/icon.png")
        .badge_url("https://example.com/badge.png")
        .notifications_ttl(3600)
        .notifications_require_interaction(true)
        .notifications_silent(true);
    let project = client.projects().update(12345, &params).await.unwrap();

    assert_project_fixture(&project, 12345);
}

#[tokio::test]
async fn update_sends_only_the_fields_that_are_set() {
    let (server, client) = setup().await;

    api_with_body(
        "PATCH",
        "/projects/12345",
        json!({ "name": "The New Project Name" }),
    )
    .respond_with(ResponseTemplate::new(200).set_body_json(project_json(12345)))
    .expect(1)
    .mount(&server)
    .await;

    client
        .projects()
        .update(
            12345,
            &ProjectUpdateParams::new().name("The New Project Name"),
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn delete_accepts_the_deletion() {
    let (server, client) = setup().await;

    api("DELETE", "/projects/12345")
        .respond_with(ResponseTemplate::new(202))
        .expect(1)
        .mount(&server)
        .await;

    client.projects().delete(12345).await.unwrap();
}
