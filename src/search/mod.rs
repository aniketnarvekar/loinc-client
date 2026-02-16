pub mod endpoint;

use crate::{Client, Error, Result};

use reqwest::{Method, Url};
use serde::{Deserialize, Serialize};

/// A typed search operation against a specific API endpoint.
pub struct Search<'a, E: endpoint::Endpoint> {
    client: &'a Client,
    endpoint: E,
}

impl<'a, E: endpoint::Endpoint> Search<'a, E> {
    /// Creates a new `Search` bound to the given `Client` and endpoint.
    pub fn new(client: &'a Client, endpoint: E) -> Self {
        Self { client, endpoint }
    }

    /// Executes the search request against the configured endpoint.
    ///
    /// # Errors
    ///
    /// Returns an error if:
    /// - the request URL cannot be constructed
    /// - the HTTP request fails
    /// - the server returns an unsuccessful status code
    /// - the response body cannot be deserialized
    pub async fn search(&self, request: &Request) -> Result<Response> {
        let url = self
            .client
            .base_url
            .join(self.endpoint.endpoint())
            .map_err(Error::InvalidUrl)?;

        let response = self
            .client
            .request(Method::GET, url)
            .query(&request)
            .send()
            .await
            .map_err(Error::Reqwest)
            .and_then(|response| response.error_for_status().map_err(Error::Reqwest))?;

        response.json().await.map_err(Error::Reqwest)
    }
}

/// Represents a search request sent to the API.
///
/// Instances are typically constructed using [`Request::builder`].
#[derive(Debug, Serialize)]
pub struct Request {
    query: String,
    #[serde(rename = "rows")]
    limit: Option<u64>,
    offset: Option<u64>,
    #[serde(rename = "sortorder")]
    sort_order: Option<String>,
    language: Option<String>,
    #[serde(rename = "includefiltercounts")]
    include_filter_count: bool,
}

impl Request {
    /// Creates a new [`RequestBuilder`] initialized with the given query string.
    pub fn builder(query: impl Into<String>) -> RequestBuilder {
        RequestBuilder::new(query)
    }
}

/// Builder for constructing a [`Request`].
///
/// This type provides a fluent interface for configuring
/// optional search parameters.
pub struct RequestBuilder {
    query: String,
    limit: Option<u64>,
    offset: Option<u64>,
    sort_order: Option<String>,
    language: Option<String>,
    include_filter_count: bool,
}

impl RequestBuilder {
    pub fn new(query: impl Into<String>) -> Self {
        Self {
            query: query.into(),
            limit: None,
            offset: None,
            sort_order: None,
            language: None,
            include_filter_count: true,
        }
    }

    pub fn query(mut self, query: impl Into<String>) -> Self {
        self.query = query.into();
        self
    }

    pub fn limit(mut self, limit: u64) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn offset(mut self, offset: u64) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn sort_order(mut self, sort_order: impl Into<String>) -> Self {
        self.sort_order = Some(sort_order.into());
        self
    }

    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = Some(language.into());
        self
    }

    pub fn include_filter_count(mut self, include_filter_count: bool) -> Self {
        self.include_filter_count = include_filter_count;
        self
    }

    pub fn build(self) -> Request {
        Request {
            query: self.query,
            limit: self.limit,
            offset: self.offset,
            sort_order: self.sort_order,
            language: self.language,
            include_filter_count: self.include_filter_count,
        }
    }
}

/// Represents a LOINC record returned by the search API.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub struct Loinc {
    pub loinc_num: Option<String>,
    pub component: Option<String>,
    pub property: Option<String>,
    pub time_aspct: Option<String>,
    pub system: Option<String>,
    pub scale_typ: Option<String>,
    pub method_typ: Option<String>,
    pub class: Option<String>,

    #[serde(rename = "VersionLastChanged")]
    pub version_last_changed: Option<String>,

    pub chng_type: Option<String>,
    pub definition_description: Option<String>,
    pub status: Option<String>,
    pub classtype: Option<i32>,
    pub formula: Option<String>,
    pub example_answers: Option<String>,
    pub survey_quest_text: Option<String>,
    pub survey_quest_src: Option<String>,
    pub unitsrequired: Option<String>,
    pub relatednames2: Option<String>,
    pub shortname: Option<String>,
    pub order_obs: Option<String>,
    pub hl7_field_subfield_id: Option<String>,
    pub external_copyright_notice: Option<String>,
    pub example_units: Option<String>,
    pub long_common_name: Option<String>,
    pub example_ucum_units: Option<String>,
    pub status_reason: Option<String>,
    pub status_text: Option<String>,
    pub change_reason_public: Option<String>,
    pub common_test_rank: Option<i32>,
    pub common_order_rank: Option<i32>,
    pub common_si_test_rank: Option<i32>,
    pub hl7_attachment_structure: Option<String>,
    pub external_copyright_link: Option<String>,
    pub panel_type: Option<String>,
    pub ask_at_order_entry: Option<String>,
    pub associated_observations: Option<String>,
    #[serde(rename = "VersionFirstReleased")]
    pub version_first_released: Option<String>,

    pub valid_hl7_attachment_request: Option<String>,

    #[serde(rename = "DisplayName")]
    pub display_name: Option<String>,

    #[serde(rename = "LHCForms")]
    pub lhc_forms: Option<String>,

    #[serde(rename = "FormalName")]
    pub formal_name: Option<String>,

    #[serde(rename = "LinguisticVariantDisplayName")]
    pub linguistic_variant_display_name: Option<String>,

    #[serde(rename = "TermDescriptions")]
    pub term_descriptions: Option<Vec<TermDescription>>,

    #[serde(rename = "CodeSystems")]
    pub code_systems: Option<Vec<String>>,

    #[serde(rename = "Tags")]
    pub tags: Option<Vec<String>>,

    #[serde(rename = "Link")]
    pub link: Option<Url>,
}

/// Represents the full response returned by the search API.
///
/// Contains summary metadata, search results, and optional filter counts.
#[derive(Debug, Clone, Deserialize)]
pub struct Response {
    #[serde(rename = "ResponseSummary")]
    pub summary: Summary,

    #[serde(rename = "Results")]
    pub results: Vec<Loinc>,

    #[serde(rename = "FilterCounts")]
    pub filter_counts: Option<FilterCounts>,
}

/// Summary metadata describing the search response.
#[derive(Debug, Clone, Deserialize)]
pub struct Summary {
    #[serde(rename = "RecordsFound")]
    pub records_found: i32,

    #[serde(rename = "StartingOffset")]
    pub starting_offset: i32,

    #[serde(rename = "RowsReturned")]
    pub rows_returned: i32,

    #[serde(rename = "LoincVersion")]
    pub loinc_version: String,

    #[serde(rename = "Copyright")]
    pub copyright: String,

    #[serde(rename = "QueryUrl")]
    pub query_url: String,

    #[serde(rename = "QueryExecutionTime")]
    pub query_execution_time: String,

    #[serde(rename = "QueryDuration")]
    pub query_duration: f64,
}

/// Aggregated counts for various filter categories returned by the API.
#[derive(Debug, Clone, Deserialize)]
pub struct FilterCounts {
    #[serde(rename = "System")]
    pub system: Option<Vec<FilterItem>>,

    #[serde(rename = "Property")]
    pub property: Option<Vec<FilterItem>>,

    #[serde(rename = "Timing")]
    pub timing: Option<Vec<FilterItem>>,

    #[serde(rename = "Scale")]
    pub scale: Option<Vec<FilterItem>>,

    #[serde(rename = "Class")]
    pub class: Option<Vec<FilterItem>>,

    #[serde(rename = "VersionFirstReleased")]
    pub version_first_released: Option<Vec<FilterItem>>,

    #[serde(rename = "VersionLastChanged")]
    pub version_last_changed: Option<Vec<FilterItem>>,

    #[serde(rename = "Tags")]
    pub tags: Option<Vec<FilterItem>>,

    #[serde(rename = "ClassType")]
    pub class_type: Option<Vec<FilterItem>>,

    #[serde(rename = "OrderObs")]
    pub order_obs: Option<Vec<FilterItem>>,

    #[serde(rename = "Status")]
    pub status: Option<Vec<FilterItem>>,
}

/// Represents a single filter value and its associated result count.
#[derive(Debug, Clone, Deserialize)]
pub struct FilterItem {
    #[serde(rename = "Label")]
    pub label: String,

    #[serde(rename = "Search")]
    pub search: String,

    #[serde(rename = "Count")]
    pub count: i32,

    #[serde(rename = "Description")]
    pub description: Option<String>,
}

/// Describes additional textual information associated with a LOINC term.
#[derive(Debug, Clone, Deserialize)]
pub struct TermDescription {
    #[serde(rename = "Description")]
    pub description: Option<String>,

    #[serde(rename = "DescriptionHtml")]
    pub description_html: Option<String>,

    #[serde(rename = "Source")]
    pub source: Option<String>,

    #[serde(rename = "Sequence")]
    pub sequence: Option<i32>,

    #[serde(rename = "Url")]
    pub url: Option<String>,

    #[serde(rename = "UrlDisplayText")]
    pub url_display_text: Option<String>,

    #[serde(rename = "Copyright")]
    pub copyright: Option<String>,
}
