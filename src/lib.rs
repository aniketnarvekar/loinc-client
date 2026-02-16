mod error;
pub mod search;

use std::env;

pub use error::{Error, Result};
use reqwest::{IntoUrl, Method, RequestBuilder};
use url::Url;

use crate::search::{Search, endpoint};

/// Represents a set of LOINC user credentials.
///
/// The `Credential` type encapsulates authentication data for a user and
/// presents an opaque, owned container for those values. Callers cannot
/// access the internal components directly and must use the crate's public
/// API (if provided) to construct, inspect, or modify instances. The type
/// is suitable for use in type positions such as [`Option`] or [`Result`],
/// and the stored data is owned rather than borrowed (see [`String`]).
pub struct Credential {
    username: String,
    password: String,
}

impl Credential {
    /// Creates a new instance from the provided arguments.
    ///
    /// # Examples
    /// ```
    /// # use loinc_client::Credential;
    /// let username = "alice";
    /// let credential = Credential::new(String::from(username), String::from("s3cr3t"));
    /// ```
    pub fn new(username: String, password: String) -> Self {
        Self { username, password }
    }

    /// Returns the username as a string slice.
    ///
    /// # Examples:
    /// ```
    /// # use loinc_client::Credential;
    /// let username = "alice";
    /// let credential = Credential::new(String::from(username), String::from("s3cr3t"));
    /// assert_eq!(credential.username(), username);
    /// ```
    pub fn username(&self) -> &str {
        &self.username
    }

    fn user_name_from_env() -> Result<String> {
        env::var("LOINC_USERNAME").map_err(Error::Env)
    }

    fn password_from_env() -> Result<String> {
        env::var("LOINC_PASSWORD").map_err(Error::Env)
    }

    /// Constructs a `Credential` from values obtained from the process environment.
    ///
    /// Requires the `LOINC_USERNAME` and `LOINC_PASSWORD` environment variables
    /// to be set.
    ///
    /// # Errors
    ///
    /// Returns an error if either environment variable is not present or
    /// cannot be read.
    pub fn from_env() -> Result<Self> {
        let username = Self::user_name_from_env()?;
        let password = Self::password_from_env()?;
        Ok(Self::new(username, password))
    }

    pub(crate) fn inject_basic_auth(&self, request_builder: RequestBuilder) -> RequestBuilder {
        request_builder.basic_auth(&self.username, Some(&self.password))
    }
}

/// Represents a client configured to send authenticated HTTP requests to the service.
pub struct Client {
    client: reqwest::Client,
    base_url: Url,
    credential: Credential,
}

impl Client {
    /// Creates new instance of `Client` from the provided components.
    pub fn new(client: reqwest::Client, base_url: Url, credential: Credential) -> Self {
        Self {
            client,
            base_url,
            credential,
        }
    }

    fn base_url_from_env() -> Result<Url> {
        env::var("LOINC_BASE_URL")
            .map_err(Error::Env)?
            .parse()
            .map_err(Error::InvalidUrl)
    }

    /// Creates a new `Client` using environment configuration and a provided
    /// [`reqwest::Client`].
    ///
    /// This constructor reads the `LOINC_BASE_URL` environment variable to
    /// determine the API base URL. Credentials are loaded via
    /// [`Credential::from_env`].
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - [`Error::Env`] if `LOINC_BASE_URL` is not set
    /// - [`Error::InvalidUrl`] if `LOINC_BASE_URL` cannot be parsed as a valid URL
    /// - any error returned by [`Credential::from_env`]
    pub fn from_env_with_client(client: reqwest::Client) -> Result<Self> {
        let base_url = Self::base_url_from_env()?;
        let credential = Credential::from_env()?;
        Ok(Self::new(client, base_url, credential))
    }

    /// Creates a new `Client` using environment configuration and a provided
    /// [`reqwest::ClientBuilder`].
    ///
    /// This builder is used to construct a [`reqwest::Client`], which is then passed to
    /// [`Client::from_env_with_client`].
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - [`Error::Reqwest`] if not able to build client.
    /// - any error returned by [`Client::from_env_with_client`]
    pub fn from_env_with_client_builder(builder: reqwest::ClientBuilder) -> Result<Self> {
        let client = builder.build().map_err(Error::Reqwest)?;
        Self::from_env_with_client(client)
    }

    /// Creates a new `Client` using environment configuration.
    ///
    /// This is equivalent to calling [`Client::from_env_with_client_builder`]
    /// with a default [`reqwest::ClientBuilder`].
    pub fn from_env() -> Result<Self> {
        let builder = reqwest::ClientBuilder::new();
        Self::from_env_with_client_builder(builder)
    }

    pub(crate) fn request<U: IntoUrl>(&self, method: Method, url: U) -> RequestBuilder {
        self.credential
            .inject_basic_auth(self.client.request(method, url))
    }

    /// Creates a [`Search`] configured for the LOINC endpoint.
    pub fn search_loinc(&self) -> Search<'_, endpoint::Loinc> {
        Search::new(self, endpoint::Loinc)
    }
}
