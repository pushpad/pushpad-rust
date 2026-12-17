use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use hmac::{Hmac, KeyInit, Mac};
use reqwest::header::{ACCEPT, USER_AGENT};
use reqwest::{Method, RequestBuilder, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;
use sha2::Sha256;

use crate::error::{ApiError, Error, Result};
use crate::notification::Notifications;
use crate::project::Projects;
use crate::sender::Senders;
use crate::subscription::Subscriptions;

/// The default base URL of the Pushpad API.
pub const DEFAULT_BASE_URL: &str = "https://pushpad.xyz/api/v1";

/// The default timeout for each request, used when no custom HTTP client is provided.
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

const USER_AGENT_VALUE: &str = concat!("pushpad-rust/", env!("CARGO_PKG_VERSION"));

/// A client for the Pushpad API.
///
/// The client is cheap to clone (it uses an [`Arc`] internally) and can be shared between tasks
/// and threads: you should create one client and reuse it, so that connections can be pooled.
///
/// # Example
///
/// ```no_run
/// use pushpad::{Client, NotificationCreateParams};
///
/// # async fn run() -> pushpad::Result<()> {
/// let client = Client::builder("AUTH_TOKEN").project_id(123).build()?;
///
/// let res = client
///     .notifications()
///     .create(&NotificationCreateParams::new().body("Hello world!"))
///     .await?;
///
/// println!("Notification {} created", res.id);
/// # Ok(())
/// # }
/// ```
#[derive(Clone)]
pub struct Client {
    inner: Arc<ClientInner>,
}

struct ClientInner {
    http: reqwest::Client,
    auth_token: String,
    project_id: Option<u64>,
    base_url: String,
    timeout: Option<Duration>,
}

impl Client {
    /// Creates a client with the given auth token and the default configuration.
    ///
    /// The auth token can be found in the user account settings on Pushpad.
    ///
    /// Use [`Client::builder`] if you want to set a default project ID or customize the client.
    ///
    /// # Panics
    ///
    /// Panics if the underlying HTTP client cannot be initialized
    /// (e.g. the TLS backend cannot be initialized), like [`reqwest::Client::new`].
    pub fn new(auth_token: impl Into<String>) -> Self {
        Self::builder(auth_token)
            .build()
            .expect("failed to initialize the HTTP client")
    }

    /// Creates a [`ClientBuilder`] to configure a client.
    ///
    /// The auth token can be found in the user account settings on Pushpad.
    pub fn builder(auth_token: impl Into<String>) -> ClientBuilder {
        ClientBuilder::new(auth_token)
    }

    /// Returns the default project ID, if one was set.
    #[must_use]
    pub fn project_id(&self) -> Option<u64> {
        self.inner.project_id
    }

    /// Returns the base URL of the API.
    #[must_use]
    pub fn base_url(&self) -> &str {
        &self.inner.base_url
    }

    /// Access the notifications API.
    #[must_use]
    pub fn notifications(&self) -> Notifications<'_> {
        Notifications::new(self, self.inner.project_id)
    }

    /// Access the subscriptions API.
    #[must_use]
    pub fn subscriptions(&self) -> Subscriptions<'_> {
        Subscriptions::new(self, self.inner.project_id)
    }

    /// Access the projects API.
    #[must_use]
    pub fn projects(&self) -> Projects<'_> {
        Projects::new(self)
    }

    /// Access the senders API.
    #[must_use]
    pub fn senders(&self) -> Senders<'_> {
        Senders::new(self)
    }

    /// Generates the HMAC signature for a user ID (`uid`).
    ///
    /// The signature is the hex-encoded HMAC-SHA256 of `data`, using the auth token as key.
    /// It is required by the JavaScript SDK when the `uid` is set from the frontend.
    ///
    /// ```
    /// let client = pushpad::Client::new("AUTH_TOKEN");
    /// let signature = client.signature_for("CURRENT_USER_ID");
    /// assert_eq!(signature.len(), 64);
    /// ```
    #[must_use]
    pub fn signature_for(&self, data: &str) -> String {
        let mut mac = Hmac::<Sha256>::new_from_slice(self.inner.auth_token.as_bytes())
            .expect("HMAC can take a key of any size");
        mac.update(data.as_bytes());
        mac.finalize()
            .into_bytes()
            .iter()
            .fold(String::with_capacity(64), |mut hex, byte| {
                use fmt::Write;
                let _ = write!(hex, "{byte:02x}");
                hex
            })
    }

    fn request(&self, method: Method, path: &str) -> RequestBuilder {
        let mut request = self
            .inner
            .http
            .request(method, format!("{}{}", self.inner.base_url, path))
            .bearer_auth(&self.inner.auth_token)
            .header(ACCEPT, "application/json")
            .header(USER_AGENT, USER_AGENT_VALUE);
        if let Some(timeout) = self.inner.timeout {
            request = request.timeout(timeout);
        }
        request
    }

    async fn execute(&self, request: RequestBuilder) -> Result<Response> {
        let response = request.send().await?;
        let status = response.status();
        if status.is_success() {
            Ok(response)
        } else {
            let body = response.text().await.unwrap_or_default();
            Err(ApiError { status, body }.into())
        }
    }

    /// Sends a GET request and returns the raw response.
    pub(crate) async fn get_response(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<Response> {
        let mut request = self.request(Method::GET, path);
        if !query.is_empty() {
            request = request.query(query);
        }
        self.execute(request).await
    }

    pub(crate) async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        query: &[(&str, String)],
    ) -> Result<T> {
        decode(self.get_response(path, query).await?).await
    }

    pub(crate) async fn post<B, T>(&self, path: &str, body: &B) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let request = self.request(Method::POST, path).json(body);
        decode(self.execute(request).await?).await
    }

    pub(crate) async fn patch<B, T>(&self, path: &str, body: &B) -> Result<T>
    where
        B: Serialize + ?Sized,
        T: DeserializeOwned,
    {
        let request = self.request(Method::PATCH, path).json(body);
        decode(self.execute(request).await?).await
    }

    pub(crate) async fn delete(&self, path: &str) -> Result<()> {
        self.execute(self.request(Method::DELETE, path)).await?;
        Ok(())
    }
}

impl fmt::Debug for Client {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("auth_token", &"[REDACTED]")
            .field("project_id", &self.inner.project_id)
            .field("base_url", &self.inner.base_url)
            .field("timeout", &self.inner.timeout)
            .finish_non_exhaustive()
    }
}

async fn decode<T: DeserializeOwned>(response: Response) -> Result<T> {
    let bytes = response.bytes().await?;
    serde_json::from_slice(&bytes).map_err(Error::Decode)
}

/// A builder to configure a [`Client`].
///
/// ```no_run
/// use std::time::Duration;
///
/// # fn run() -> pushpad::Result<()> {
/// let client = pushpad::Client::builder("AUTH_TOKEN")
///     .project_id(123)
///     .timeout(Duration::from_secs(10))
///     .build()?;
/// # Ok(())
/// # }
/// ```
#[must_use]
pub struct ClientBuilder {
    auth_token: String,
    project_id: Option<u64>,
    base_url: String,
    timeout: Option<Duration>,
    http_client: Option<reqwest::Client>,
}

impl ClientBuilder {
    /// Creates a builder with the given auth token.
    pub fn new(auth_token: impl Into<String>) -> Self {
        Self {
            auth_token: auth_token.into(),
            project_id: None,
            base_url: DEFAULT_BASE_URL.to_owned(),
            timeout: None,
            http_client: None,
        }
    }

    /// Sets the default project ID, used by the notifications and subscriptions APIs.
    ///
    /// The project ID can be found in the project settings on Pushpad.
    /// If your application uses multiple projects, you can also set the project
    /// for a single request with `for_project`
    /// (e.g. [`Notifications::for_project`](crate::Notifications::for_project)).
    pub fn project_id(mut self, project_id: u64) -> Self {
        self.project_id = Some(project_id);
        self
    }

    /// Sets the base URL of the API (default: [`DEFAULT_BASE_URL`]).
    pub fn base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Sets the timeout for each request.
    ///
    /// The default is [`DEFAULT_TIMEOUT`], unless you provide a custom HTTP client
    /// with [`ClientBuilder::http_client`]: in that case the timeout configured
    /// on that client is used, unless you also set this option.
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = Some(timeout);
        self
    }

    /// Uses a custom [`reqwest::Client`], for example to configure a proxy.
    pub fn http_client(mut self, http_client: reqwest::Client) -> Self {
        self.http_client = Some(http_client);
        self
    }

    /// Builds the [`Client`].
    ///
    /// # Errors
    ///
    /// Returns [`Error::InvalidBaseUrl`] if the base URL is not valid, or [`Error::Http`]
    /// if the HTTP client cannot be initialized (e.g. the TLS backend cannot be initialized).
    pub fn build(self) -> Result<Client> {
        url::Url::parse(&self.base_url).map_err(Error::InvalidBaseUrl)?;
        let base_url = self.base_url.trim_end_matches('/').to_owned();

        let http = match self.http_client {
            Some(http) => http,
            None => reqwest::Client::builder()
                .timeout(self.timeout.unwrap_or(DEFAULT_TIMEOUT))
                .build()?,
        };

        Ok(Client {
            inner: Arc::new(ClientInner {
                http,
                auth_token: self.auth_token,
                project_id: self.project_id,
                base_url,
                timeout: self.timeout,
            }),
        })
    }
}

impl fmt::Debug for ClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ClientBuilder")
            .field("auth_token", &"[REDACTED]")
            .field("project_id", &self.project_id)
            .field("base_url", &self.base_url)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}
