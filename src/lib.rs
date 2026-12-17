//! # Pushpad - Web Push Notifications
//!
//! Rust client for the [Pushpad](https://pushpad.xyz) API: send web push notifications
//! and manage subscriptions, projects and senders.
//!
//! The client is asynchronous, so you need an async runtime like [Tokio](https://tokio.rs).
//!
//! # Getting started
//!
//! Create a [`Client`] with your auth token (from the user account settings) and,
//! optionally, a default project ID (from the project settings):
//!
//! ```no_run
//! use pushpad::{Client, NotificationCreateParams, NotificationListParams};
//!
//! # async fn run() -> pushpad::Result<()> {
//! let client = Client::builder("AUTH_TOKEN").project_id(123).build()?;
//!
//! // send a notification to some users
//! let res = client
//!     .notifications()
//!     .create(
//!         &NotificationCreateParams::new()
//!             .body("Hello world!")
//!             .uids(["user1", "user2"]),
//!     )
//!     .await?;
//! println!("Notification {} sent to {:?} devices", res.id, res.scheduled);
//!
//! // list the latest notifications of another project
//! let notifications = client
//!     .notifications()
//!     .for_project(456)
//!     .list(&NotificationListParams::new().page(1))
//!     .await?;
//! # Ok(())
//! # }
//! ```
//!
//! The API is organized in resources, accessible from the client:
//!
//! - [`Client::notifications`]: create (send), list, get and cancel notifications
//! - [`Client::subscriptions`]: create, list, count, get, update and delete subscriptions
//! - [`Client::projects`]: create, list, get, update and delete projects
//! - [`Client::senders`]: create, list, get, update and delete senders
//!
//! # Errors
//!
//! All the API methods return a [`Result`]: HTTP errors returned by the API are
//! represented by [`Error::Api`], which exposes the HTTP status code and the response body.
//!
//! # Cargo features
//!
//! - `rustls` (enabled by default): use [rustls](https://crates.io/crates/rustls) for TLS.
//! - `native-tls`: use the native TLS implementation of the platform.

#![forbid(unsafe_code)]
#![warn(missing_docs, missing_debug_implementations)]

mod client;
mod error;
mod macros;
mod notification;
mod project;
mod sender;
mod subscription;

pub use client::{Client, ClientBuilder, DEFAULT_BASE_URL, DEFAULT_TIMEOUT};
pub use error::{ApiError, Error, Result};
pub use notification::{
    Notification, NotificationAction, NotificationCreateParams, NotificationCreateResponse,
    NotificationListParams, Notifications,
};
pub use project::{Project, ProjectCreateParams, ProjectUpdateParams, Projects};
pub use sender::{Sender, SenderCreateParams, SenderUpdateParams, Senders};
pub use subscription::{
    Subscription, SubscriptionCountParams, SubscriptionCreateParams, SubscriptionListParams,
    SubscriptionUpdateParams, Subscriptions,
};

/// Re-export of [`jiff`], used for dates and times (e.g. [`NotificationCreateParams::send_at`]).
pub use jiff;
/// Re-export of [`reqwest`], the HTTP client used by this library
/// (e.g. to configure a custom client with [`ClientBuilder::http_client`]).
pub use reqwest;
pub use reqwest::StatusCode;
