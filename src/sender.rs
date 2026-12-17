use std::fmt;

use jiff::Timestamp;
use serde::{Deserialize, Serialize};

use crate::client::Client;
use crate::error::Result;
use crate::macros::setters;

const REDACTED: &str = "[REDACTED]";

/// A sender: the owner of the subscriptions and the signer of the notifications.
///
/// It includes the VAPID keys used for Web Push.
/// The [`Debug`] output doesn't include the private key, so that it isn't leaked in logs.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Sender {
    /// A unique identifier for the sender.
    pub id: u64,
    /// The human-readable name of the sender.
    pub name: String,
    /// The VAPID private key used to sign notifications (PEM).
    pub vapid_private_key: String,
    /// The VAPID public key associated with the subscriptions (PEM).
    pub vapid_public_key: String,
    /// When the sender was created.
    pub created_at: Timestamp,
}

impl fmt::Debug for Sender {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Sender")
            .field("id", &self.id)
            .field("name", &self.name)
            .field("vapid_private_key", &REDACTED)
            .field("vapid_public_key", &self.vapid_public_key)
            .field("created_at", &self.created_at)
            .finish()
    }
}

/// The parameters to create a sender.
///
/// Do not set the VAPID keys if you want them to be generated automatically.
/// The [`Debug`] output doesn't include the private key, so that it isn't leaked in logs.
///
/// ```
/// use pushpad::SenderCreateParams;
///
/// let params = SenderCreateParams::new().name("My Sender");
/// ```
#[derive(Clone, Default, PartialEq, Eq, Serialize)]
pub struct SenderCreateParams {
    /// The human-readable name of the sender (required).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// The VAPID private key (PEM), to import an existing key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vapid_private_key: Option<String>,
    /// The VAPID public key (PEM), to import an existing key.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vapid_public_key: Option<String>,
}

impl SenderCreateParams {
    /// Creates empty parameters: use the setters to set the fields (the name is required).
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        /// Sets the human-readable name of the sender (required).
        string name;
        /// Sets the VAPID private key (PEM), to import an existing key.
        string vapid_private_key;
        /// Sets the VAPID public key (PEM), to import an existing key.
        string vapid_public_key;
    }
}

impl fmt::Debug for SenderCreateParams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SenderCreateParams")
            .field("name", &self.name)
            .field(
                "vapid_private_key",
                &self.vapid_private_key.as_ref().map(|_| REDACTED),
            )
            .field("vapid_public_key", &self.vapid_public_key)
            .finish()
    }
}

/// The parameters to update a sender.
///
/// Only the fields that are set are updated.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct SenderUpdateParams {
    /// The human-readable name of the sender.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}

impl SenderUpdateParams {
    /// Creates empty parameters: use the setters to choose the fields to update.
    pub fn new() -> Self {
        Self::default()
    }

    setters! {
        /// Sets the human-readable name of the sender.
        string name;
    }
}

/// The senders API, returned by [`Client::senders`].
#[derive(Debug, Clone, Copy)]
pub struct Senders<'a> {
    client: &'a Client,
}

impl<'a> Senders<'a> {
    pub(crate) fn new(client: &'a Client) -> Self {
        Self { client }
    }

    /// Creates a new sender.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn create(self, params: &SenderCreateParams) -> Result<Sender> {
        self.client.post("/senders", params).await
    }

    /// Lists all the senders in your account.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn list(self) -> Result<Vec<Sender>> {
        self.client.get("/senders", &[]).await
    }

    /// Gets a sender.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails (e.g. a `404 Not Found` [`Error::Api`](crate::Error::Api)
    /// if the sender doesn't exist).
    pub async fn get(self, sender_id: u64) -> Result<Sender> {
        self.client.get(&format!("/senders/{sender_id}"), &[]).await
    }

    /// Updates a sender.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn update(self, sender_id: u64, params: &SenderUpdateParams) -> Result<Sender> {
        self.client
            .patch(&format!("/senders/{sender_id}"), params)
            .await
    }

    /// Deletes a sender permanently.
    ///
    /// You cannot delete a sender if it has associated projects.
    ///
    /// # Errors
    ///
    /// Returns an error if the request fails.
    pub async fn delete(self, sender_id: u64) -> Result<()> {
        self.client.delete(&format!("/senders/{sender_id}")).await
    }
}
