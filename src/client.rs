use thiserror::Error;

#[derive(Error, Debug)]
pub enum ClientError {
    #[error("HTTP request failed: {0}")]
    Request(String),

    #[error("Failed to parse response: {0}")]
    Parse(String),

    #[error("Location not found: {0}")]
    NotFound(String),
}

/// Trait abstracting HTTP GET requests.
///
/// Production code uses `LiveHttpClient`. Tests use `MockHttpClient`
/// backed by fixture files. This keeps tests offline and deterministic.
pub trait HttpClient {
    /// Perform a GET request and return the response body as a string.
    fn get(&self, url: &str) -> Result<String, ClientError>;
}

/// Real HTTP client using reqwest (blocking).
pub struct LiveHttpClient;

impl HttpClient for LiveHttpClient {
    fn get(&self, url: &str) -> Result<String, ClientError> {
        let response = reqwest::blocking::get(url)
            .map_err(|e| ClientError::Request(e.to_string()))?;

        if !response.status().is_success() {
            return Err(ClientError::Request(format!(
                "HTTP {}",
                response.status()
            )));
        }

        response
            .text()
            .map_err(|e| ClientError::Parse(e.to_string()))
    }
}

/// Mock HTTP client for testing. Returns fixture data based on URL patterns.
#[cfg(test)]
pub struct MockHttpClient {
    pub responses: std::collections::HashMap<String, String>,
}

#[cfg(test)]
impl MockHttpClient {
    pub fn new() -> Self {
        Self {
            responses: std::collections::HashMap::new(),
        }
    }

    /// Register a response for any URL containing the given substring.
    pub fn on_url_containing(&mut self, pattern: &str, response: &str) {
        self.responses
            .insert(pattern.to_string(), response.to_string());
    }
}

#[cfg(test)]
impl HttpClient for MockHttpClient {
    fn get(&self, url: &str) -> Result<String, ClientError> {
        for (pattern, response) in &self.responses {
            if url.contains(pattern) {
                return Ok(response.clone());
            }
        }
        Err(ClientError::Request(format!(
            "No mock response for URL: {url}"
        )))
    }
}
