use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::macros::setters;

/// A web push notification sent with Pushpad.
///
/// It includes the content of the notification, the targeting options and the stats
/// about the sending status and clicks.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Notification {
    /// A unique identifier for the notification.
    pub id: u64,
    /// The ID of the project the notification belongs to.
    pub project_id: u64,
    /// The title of the push notification.
    pub title: String,
    /// The main text of the push notification.
    pub body: String,
    /// The URL the user is redirected to when they click the push notification.
    pub target_url: String,
    /// The URL of an image used as the notification icon.
    pub icon_url: Option<String>,
    /// The URL of a small image displayed when there is not enough space
    /// to display the full notification (e.g. Android status bar).
    pub badge_url: Option<String>,
    /// The URL of an image displayed in the notification content.
    pub image_url: Option<String>,
    /// The number of seconds after which the notification is dropped if the device is offline.
    pub ttl: u64,
    /// Whether the browser should not close the notification automatically after a few seconds.
    pub require_interaction: bool,
    /// Whether the notification sound and vibration are disabled.
    pub silent: bool,
    /// Whether the notification is a time-sensitive alert that must wake up sleeping devices.
    pub urgent: bool,
    /// An arbitrary string passed as an argument to the action button callbacks.
    pub custom_data: Option<String>,
    /// The action buttons of the notification.
    #[serde(default)]
    pub actions: Vec<NotificationAction>,
    /// Whether the notification is bookmarked in the Pushpad dashboard.
    pub starred: bool,
    /// The time when the notification will be sent, for scheduled notifications.
    pub send_at: Option<Timestamp>,
    /// The custom metrics used to aggregate the stats of the notification.
    #[serde(default)]
    pub custom_metrics: Vec<String>,
    /// The user IDs targeted by the notification (`None` means no filter on user IDs).
    pub uids: Option<Vec<String>>,
    /// The tags targeted by the notification (`None` means no filter on tags).
    pub tags: Option<Vec<String>>,
    /// When the notification was created.
    pub created_at: Timestamp,
    /// The number of notifications that were sent successfully.
    #[serde(default)]
    pub successfully_sent_count: u64,
    /// The number of notifications that were clicked or opened.
    #[serde(default)]
    pub opened_count: u64,
    /// The number of deliveries that are still in the sending queue.
    #[serde(default)]
    pub scheduled_count: u64,
    /// Whether the deliveries have not started yet: in this case you can try to cancel the notification.
    #[serde(default)]
    pub scheduled: bool,
    /// Whether the notification has been cancelled (on purpose or by the system).
    #[serde(default)]
    pub cancelled: bool,
}

/// An action button displayed in a notification.
///
/// ```
/// use pushpad::NotificationAction;
///
/// let action = NotificationAction::new()
///     .title("My Button 1")
///     .target_url("https://example.com/button-link")
///     .icon("https://example.com/assets/button-icon.png")
///     .action("myActionName");
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotificationAction {
    /// The label of the action button.
    pub title: String,
    /// The page that opens up when the user clicks the button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_url: Option<String>,
    /// The URL of a small icon for the action button.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    /// An ID for the action that can be used to trigger a JavaScript callback
    /// (it must be a string of word characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub action: Option<String>,
}

impl NotificationAction {
    /// Creates an empty action button: use the setters to set the fields (the title is required).
    pub fn new() -> Self {
        Self::default()
    }

    /// Sets the label of the action button (required).
    #[must_use]
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    setters! {
        /// Sets the page that opens up when the user clicks the button.
        string target_url;
        /// Sets the URL of a small icon for the action button.
        string icon;
        /// Sets an ID for the action that can be used to trigger a JavaScript callback.
        string action;
    }
}

/// The parameters to create (send) a notification.
///
/// Only the `body` is required: the other fields are optional and, when they are not set,
/// the defaults from the project settings are used.
///
/// ```
/// use pushpad::NotificationCreateParams;
///
/// let params = NotificationCreateParams::new()
///     .body("Hello world!")
///     .title("Website Name")
///     .target_url("https://example.com")
///     .uids(["user1", "user2"]);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct NotificationCreateParams {
    /// The main text of the push notification (required).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub body: Option<String>,
    /// The title of the notification (defaults to the project name).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    /// The link opened on notification click (defaults to the project website).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub target_url: Option<String>,
    /// The icon of the notification (defaults to the project icon).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    /// The small icon displayed in the status bar (defaults to the project badge).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub badge_url: Option<String>,
    /// An image to display in the notification content.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image_url: Option<String>,
    /// Drop the notification after this number of seconds if a device is offline.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ttl: Option<u64>,
    /// Prevent Chrome on desktop from automatically closing the notification after a few seconds.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_interaction: Option<bool>,
    /// Disable the notification sound and vibration.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub silent: Option<bool>,
    /// Mark the notification as a time-sensitive alert (e.g. incoming phone call).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub urgent: Option<bool>,
    /// A string that is passed as an argument to action button callbacks.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_data: Option<String>,
    /// The action buttons of the notification.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub actions: Option<Vec<NotificationAction>>,
    /// Bookmark the notification in the Pushpad dashboard.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub starred: Option<bool>,
    /// Send the notification at this time, instead of immediately (scheduled notification).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub send_at: Option<Timestamp>,
    /// Add the notification to these custom categories for stats aggregation (up to 3).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_metrics: Option<Vec<String>>,
    /// Send the notification only to these user IDs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uids: Option<Vec<String>>,
    /// Send the notification only to the subscribers that match these tags (or boolean expressions).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl NotificationCreateParams {
    /// Creates empty parameters: use the setters to set the fields (the body is required).
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        /// Sets the main text of the push notification (required).
        string body;
        /// Sets the title of the notification (defaults to the project name).
        string title;
        /// Sets the link opened on notification click (defaults to the project website).
        string target_url;
        /// Sets the icon of the notification (defaults to the project icon).
        string icon_url;
        /// Sets the small icon displayed in the status bar (defaults to the project badge).
        string badge_url;
        /// Sets an image to display in the notification content.
        string image_url;
        /// Drops the notification after this number of seconds if a device is offline.
        value ttl: u64;
        /// Prevents Chrome on desktop from automatically closing the notification after a few seconds.
        value require_interaction: bool;
        /// Disables the notification sound and vibration.
        value silent: bool;
        /// Marks the notification as a time-sensitive alert (e.g. incoming phone call).
        value urgent: bool;
        /// Sets a string that is passed as an argument to action button callbacks.
        string custom_data;
        /// Bookmarks the notification in the Pushpad dashboard.
        value starred: bool;
        /// Schedules the notification to be sent at the given time (max 5 days in the future).
        value send_at: Timestamp;
        /// Adds the notification to custom categories for stats aggregation (up to 3 metrics).
        strings custom_metrics;
        /// Sends the notification only to these user IDs.
        ///
        /// Note that an empty list means that the notification is not sent to anyone.
        strings uids;
        /// Sends the notification only to the subscribers that have at least one of these tags.
        ///
        /// You can also use boolean expressions, with the operators `!`, `&&`, `||`
        /// (from highest to lowest precedence) and parentheses.
        /// Note that an empty list means that the notification is not sent to anyone.
        strings tags;
    }

    /// Adds some action buttons to the notification.
    #[must_use]
    pub fn actions(mut self, actions: impl IntoIterator<Item = NotificationAction>) -> Self {
        self.actions = Some(actions.into_iter().collect());
        self
    }
}

/// The response returned when a notification is created.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct NotificationCreateResponse {
    /// The notification ID.
    pub id: u64,
    /// The estimated number of devices that will receive the notification.
    ///
    /// Not available for scheduled notifications.
    pub scheduled: Option<u64>,
    /// The user IDs, among those specified in the request, that are subscribed to notifications.
    ///
    /// Available only if you specify some user IDs in the request.
    /// Not available for scheduled notifications.
    pub uids: Option<Vec<String>>,
    /// The time when the notification will be sent.
    ///
    /// Available only for scheduled notifications.
    pub send_at: Option<Timestamp>,
}

/// The parameters to list the notifications of a project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NotificationListParams {
    /// The page of results to retrieve (starting from 1).
    pub page: Option<u32>,
}

impl NotificationListParams {
    /// Creates the parameters with the default values.
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        /// Sets the page of results to retrieve (starting from 1).
        value page: u32;
    }

    fn to_query(&self) -> Vec<(&'static str, String)> {
        self.page
            .map(|page| ("page", page.to_string()))
            .into_iter()
            .collect()
    }
}

/// The notifications API, returned by [`Client::notifications`].
///
/// The [`create`](Notifications::create) and [`list`](Notifications::list) methods
/// use the default project ID of the client, unless you set another project with
/// [`for_project`](Notifications::for_project).
#[derive(Debug, Clone, Copy)]
pub struct Notifications<'a> {
    client: &'a Client,
    project_id: Option<u64>,
}

impl<'a> Notifications<'a> {
    pub(crate) fn new(client: &'a Client, project_id: Option<u64>) -> Self {
        Self { client, project_id }
    }

    /// Uses the given project, instead of the default project of the client.
    #[must_use]
    pub fn for_project(mut self, project_id: u64) -> Self {
        self.project_id = Some(project_id);
        self
    }

    fn project_id(&self) -> Result<u64> {
        self.project_id.ok_or(Error::MissingProjectId)
    }

    /// Creates and sends a new notification.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingProjectId`] if no project ID is set,
    /// or an error if the request fails.
    pub async fn create(
        self,
        params: &NotificationCreateParams,
    ) -> Result<NotificationCreateResponse> {
        let project_id = self.project_id()?;
        self.client
            .post(&format!("/projects/{project_id}/notifications"), params)
            .await
    }

    /// Creates and sends a new notification (alias of [`create`](Notifications::create)).
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingProjectId`] if no project ID is set,
    /// or an error if the request fails.
    pub async fn send(
        self,
        params: &NotificationCreateParams,
    ) -> Result<NotificationCreateResponse> {
        self.create(params).await
    }

    /// Lists the latest notifications of the project (only the notifications created in the last 35 days).
    ///
    /// The results are paginated: use [`NotificationListParams::page`] to get the other pages.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingProjectId`] if no project ID is set,
    /// or an error if the request fails.
    pub async fn list(self, params: &NotificationListParams) -> Result<Vec<Notification>> {
        let project_id = self.project_id()?;
        self.client
            .get(
                &format!("/projects/{project_id}/notifications"),
                &params.to_query(),
            )
            .await
    }

    /// Gets a notification and its stats (only the notifications created in the last 35 days).
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails (e.g. a `404 Not Found` [`Error::Api`]
    /// if the notification doesn't exist).
    pub async fn get(self, notification_id: u64) -> Result<Notification> {
        self.client
            .get(&format!("/notifications/{notification_id}"), &[])
            .await
    }

    /// Cancels a scheduled notification.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails (e.g. a `422 Unprocessable Entity`
    /// [`Error::Api`] if the notification cannot be cancelled).
    pub async fn cancel(self, notification_id: u64) -> Result<()> {
        self.client
            .delete(&format!("/notifications/{notification_id}/cancel"))
            .await
    }
}
