use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::client::Client;
use crate::error::Result;
use crate::macros::setters;

/// A project on Pushpad (usually one for each website that sends notifications).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Project {
    /// A unique identifier for the project.
    pub id: u64,
    /// The ID of the sender associated with the project.
    pub sender_id: u64,
    /// The human-readable name of the project.
    pub name: String,
    /// The URL of the project (also the default URL for notifications).
    pub website: String,
    /// The default icon for notifications.
    pub icon_url: Option<String>,
    /// The default badge (small icon displayed in the status bar) for notifications.
    pub badge_url: Option<String>,
    /// Drop the notifications that cannot be delivered within this number of seconds.
    pub notifications_ttl: u64,
    /// Whether the notifications require user interaction to be closed.
    pub notifications_require_interaction: bool,
    /// Whether the sound and vibration of notifications are disabled.
    pub notifications_silent: bool,
    /// When the project was created.
    pub created_at: DateTime<Utc>,
}

/// The parameters to create a project.
///
/// ```
/// use pushpad::ProjectCreateParams;
///
/// let params = ProjectCreateParams::new(98765, "My Project", "https://example.com")
///     .notifications_ttl(604800);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ProjectCreateParams {
    /// The ID of the sender associated with the project (required).
    pub sender_id: u64,
    /// The human-readable name of the project (required).
    pub name: String,
    /// The URL of the project (required).
    pub website: String,
    /// The default icon for notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// The default badge (small icon displayed in the status bar) for notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge_url: Option<String>,
    /// Drop the notifications that cannot be delivered within this number of seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications_ttl: Option<u64>,
    /// Require user interaction to close the notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications_require_interaction: Option<bool>,
    /// Disable the sound and vibration of notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications_silent: Option<bool>,
}

impl ProjectCreateParams {
    /// Creates the parameters for a project with the required attributes:
    /// the sender ID, the name and the website.
    pub fn new(sender_id: u64, name: impl Into<String>, website: impl Into<String>) -> Self {
        Self {
            sender_id,
            name: name.into(),
            website: website.into(),
            ..Self::default()
        }
    }

    setters! {
        /// Sets the default icon for notifications.
        string icon_url;
        /// Sets the default badge (small icon displayed in the status bar) for notifications.
        string badge_url;
        /// Drops the notifications that cannot be delivered within this number of seconds.
        value notifications_ttl: u64;
        /// Requires user interaction to close the notifications.
        value notifications_require_interaction: bool;
        /// Disables the sound and vibration of notifications.
        value notifications_silent: bool;
    }
}

/// The parameters to update a project.
///
/// Only the fields that are set are updated.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct ProjectUpdateParams {
    /// The human-readable name of the project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The URL of the project.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub website: Option<String>,
    /// The default icon for notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// The default badge (small icon displayed in the status bar) for notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge_url: Option<String>,
    /// Drop the notifications that cannot be delivered within this number of seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications_ttl: Option<u64>,
    /// Require user interaction to close the notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications_require_interaction: Option<bool>,
    /// Disable the sound and vibration of notifications.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notifications_silent: Option<bool>,
}

impl ProjectUpdateParams {
    /// Creates empty parameters: use the setters to choose the fields to update.
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        /// Sets the human-readable name of the project.
        string name;
        /// Sets the URL of the project.
        string website;
        /// Sets the default icon for notifications.
        string icon_url;
        /// Sets the default badge (small icon displayed in the status bar) for notifications.
        string badge_url;
        /// Drops the notifications that cannot be delivered within this number of seconds.
        value notifications_ttl: u64;
        /// Requires user interaction to close the notifications.
        value notifications_require_interaction: bool;
        /// Disables the sound and vibration of notifications.
        value notifications_silent: bool;
    }
}

/// The projects API, returned by [`Client::projects`].
#[derive(Debug, Clone, Copy)]
pub struct Projects<'a> {
    client: &'a Client,
}

impl<'a> Projects<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Creates a new project.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn create(self, params: &ProjectCreateParams) -> Result<Project> {
        self.client.post("/projects", params).await
    }

    /// Lists all the projects in your account.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn list(self) -> Result<Vec<Project>> {
        self.client.get("/projects", &[]).await
    }

    /// Gets a project.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails (e.g. a `404 Not Found` [`Error::Api`](crate::Error::Api)
    /// if the project doesn't exist).
    pub async fn get(self, project_id: u64) -> Result<Project> {
        self.client
            .get(&format!("/projects/{project_id}"), &[])
            .await
    }

    /// Updates a project.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn update(self, project_id: u64, params: &ProjectUpdateParams) -> Result<Project> {
        self.client
            .patch(&format!("/projects/{project_id}"), params)
            .await
    }

    /// Deletes a project.
    ///
    /// The project is deleted asynchronously: the actual processing is performed later.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn delete(self, project_id: u64) -> Result<()> {
        self.client.delete(&format!("/projects/{project_id}")).await
    }
}
