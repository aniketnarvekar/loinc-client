/// Represents an API endpoint that can be used with [`super::Search`].
///
/// Types implementing this trait define the relative path used when
/// constructing request URLs.
pub trait Endpoint {
    /// Returns the relative path for the endpoint.
    ///
    /// The returned string must be a valid path segment that can be
    /// joined with the client's base URL.
    fn endpoint(&self) -> &'static str;
}

/// Endpoint representing the LOINC search API.
pub struct Loinc;

impl Endpoint for Loinc {
    fn endpoint(&self) -> &'static str {
        "/searchapi/loincs"
    }
}
