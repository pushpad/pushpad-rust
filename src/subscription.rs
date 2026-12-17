use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::client::Client;
use crate::error::{Error, Result};
use crate::macros::setters;

/// A subscription to push notifications (one for each browser that receives the notifications).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Subscription {
    /// A unique identifier for the subscription.
    pub id: u64,
    /// The ID of the project the subscription belongs to.
    pub project_id: u64,
    /// The push endpoint of the browser (it uniquely identifies the subscription).
    pub endpoint: String,
    /// The `p256dh` key of the push subscription (ECDH public key).
    pub p256dh: Option<String>,
    /// The `auth` secret of the push subscription.
    pub auth: Option<String>,
    /// The user ID associated with the subscription.
    pub uid: Option<String>,
    /// The tags associated with the subscription.
    #[serde(default)]
    pub tags: Vec<String>,
    /// The last time that a notification sent to this subscription was clicked.
    pub last_click_at: Option<Timestamp>,
    /// When the subscription was created.
    pub created_at: Timestamp,
}

/// The parameters to create (import) a subscription.
///
/// ```
/// use pushpad::SubscriptionCreateParams;
///
/// let params = SubscriptionCreateParams::new()
///     .endpoint("https://example.com/push/f7Q1Eyf7EyfAb1")
///     .uid("user1")
///     .tags(["tag1", "tag2"]);
/// ```
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SubscriptionCreateParams {
    /// The push endpoint of the browser (required).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub endpoint: Option<String>,
    /// The `p256dh` key of the push subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub p256dh: Option<String>,
    /// The `auth` secret of the push subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auth: Option<String>,
    /// The user ID associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    /// The tags associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl SubscriptionCreateParams {
    /// Creates empty parameters: use the setters to set the fields (the endpoint is required).
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        /// Sets the push endpoint of the browser (required).
        string endpoint;
        /// Sets the `p256dh` key of the push subscription.
        string p256dh;
        /// Sets the `auth` secret of the push subscription.
        string auth;
        /// Sets the user ID associated with the subscription.
        string uid;
        /// Sets the tags associated with the subscription.
        strings tags;
    }
}

/// The parameters to update a subscription.
///
/// Only the fields that are set are updated.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SubscriptionUpdateParams {
    /// The user ID associated with the subscription.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub uid: Option<String>,
    /// The tags associated with the subscription (they replace the existing tags).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

impl SubscriptionUpdateParams {
    /// Creates empty parameters: use the setters to choose the fields to update.
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        /// Sets the user ID associated with the subscription.
        string uid;
        /// Sets the tags associated with the subscription (they replace the existing tags).
        strings tags;
    }
}

/// The parameters to list the subscriptions of a project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubscriptionListParams {
    /// The page of results to retrieve (starting from 1).
    pub page: Option<u32>,
    /// The number of subscriptions per page.
    pub per_page: Option<u32>,
    /// Return only the subscriptions that have one of these user IDs.
    pub uids: Option<Vec<String>>,
    /// Return only the subscriptions that have at least one of these tags (or boolean expressions).
    pub tags: Option<Vec<String>>,
}

impl SubscriptionListParams {
    /// Creates the parameters with the default values (no filters).
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        /// Sets the page of results to retrieve (starting from 1).
        value page: u32;
        /// Sets the number of subscriptions per page.
        value per_page: u32;
        /// Returns only the subscriptions that have one of these user IDs.
        strings uids;
        /// Returns only the subscriptions that have at least one of these tags.
        ///
        /// You can also use boolean expressions, like `"sports && travel"`.
        strings tags;
    }

    fn to_query(&self) -> Vec<(&'static str, String)> {
        let mut query = Vec::new();
        if let Some(page) = self.page {
            query.push(("page", page.to_string()));
        }
        if let Some(per_page) = self.per_page {
            query.push(("per_page", per_page.to_string()));
        }
        push_filters(&mut query, self.uids.as_deref(), self.tags.as_deref());
        query
    }
}

/// The parameters to count the subscriptions of a project.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubscriptionCountParams {
    /// Count only the subscriptions that have one of these user IDs.
    pub uids: Option<Vec<String>>,
    /// Count only the subscriptions that have at least one of these tags (or boolean expressions).
    pub tags: Option<Vec<String>>,
}

impl SubscriptionCountParams {
    /// Creates the parameters with the default values (no filters).
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        /// Counts only the subscriptions that have one of these user IDs.
        strings uids;
        /// Counts only the subscriptions that have at least one of these tags.
        ///
        /// You can also use boolean expressions, like `"sports && travel"`.
        strings tags;
    }

    fn to_query(&self) -> Vec<(&'static str, String)> {
        let mut query = Vec::new();
        push_filters(&mut query, self.uids.as_deref(), self.tags.as_deref());
        query
    }
}

fn push_filters(
    query: &mut Vec<(&'static str, String)>,
    uids: Option<&[String]>,
    tags: Option<&[String]>,
) {
    let uids = uids.unwrap_or_default().iter();
    let tags = tags.unwrap_or_default().iter();
    query.extend(uids.map(|uid| ("uids[]", uid.clone())));
    query.extend(tags.map(|tag| ("tags[]", tag.clone())));
}

/// The subscriptions API, returned by [`Client::subscriptions`].
///
/// All the methods use the default project ID of the client, unless you set
/// another project with [`for_project`](Subscriptions::for_project).
#[derive(Debug, Clone, Copy)]
pub struct Subscriptions<'a> {
    client: &'a Client,
    project_id: Option<u64>,
}

impl<'a> Subscriptions<'a> {
    pub(crate) fn new(client: &'a Client, project_id: Option<u64>) -> Self {
        Self { client, project_id }
    }

    /// Uses the given project, instead of the default project of the client.
    #[must_use]
    pub fn for_project(mut self, project_id: u64) -> Self {
        self.project_id = Some(project_id);
        self
    }

    fn path(&self) -> Result<String> {
        let project_id = self.project_id.ok_or(Error::MissingProjectId)?;
        Ok(format!("/projects/{project_id}/subscriptions"))
    }

    /// Creates a new subscription.
    ///
    /// This is mainly intended to import subscriptions from another service:
    /// usually you collect the subscriptions using the JavaScript SDK.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingProjectId`] if no project ID is set,
    /// or an error if the request fails.
    pub async fn create(self, params: &SubscriptionCreateParams) -> Result<Subscription> {
        self.client.post(&self.path()?, params).await
    }

    /// Lists the subscriptions of the project, optionally filtered by user IDs or tags.
    ///
    /// The results are paginated: use [`SubscriptionListParams::page`] and
    /// [`SubscriptionListParams::per_page`] to get the full list in multiple requests.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingProjectId`] if no project ID is set,
    /// or an error if the request fails.
    pub async fn list(self, params: &SubscriptionListParams) -> Result<Vec<Subscription>> {
        self.client.get(&self.path()?, &params.to_query()).await
    }

    /// Counts the subscriptions of the project, optionally filtered by user IDs or tags.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingProjectId`] if no project ID is set,
    /// [`Error::UnexpectedResponse`] if the response doesn't include a valid
    /// `X-Total-Count` header, or an error if the request fails.
    pub async fn count(self, params: &SubscriptionCountParams) -> Result<u64> {
        let mut query = params.to_query();
        query.push(("per_page", "1".to_owned()));
        let response = self.client.get_response(&self.path()?, &query).await?;
        response
            .headers()
            .get("X-Total-Count")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.trim().parse().ok())
            .ok_or_else(|| {
                Error::UnexpectedResponse("missing or invalid X-Total-Count header".to_owned())
            })
    }

    /// Gets a subscription.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingProjectId`] if no project ID is set,
    /// or an error if the request fails (e.g. a `404 Not Found` [`Error::Api`]
    /// if the subscription doesn't exist).
    pub async fn get(self, subscription_id: u64) -> Result<Subscription> {
        let path = format!("{}/{subscription_id}", self.path()?);
        self.client.get(&path, &[]).await
    }

    /// Updates a subscription.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingProjectId`] if no project ID is set,
    /// or an error if the request fails.
    pub async fn update(
        self,
        subscription_id: u64,
        params: &SubscriptionUpdateParams,
    ) -> Result<Subscription> {
        let path = format!("{}/{subscription_id}", self.path()?);
        self.client.patch(&path, params).await
    }

    /// Deletes a subscription permanently.
    ///
    /// # Errors
    ///
    /// Returns [`Error::MissingProjectId`] if no project ID is set,
    /// or an error if the request fails.
    pub async fn delete(self, subscription_id: u64) -> Result<()> {
        let path = format!("{}/{subscription_id}", self.path()?);
        self.client.delete(&path).await
    }
}
