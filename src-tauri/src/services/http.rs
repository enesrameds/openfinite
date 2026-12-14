use std::time::Duration;

use thiserror::Error;

const MAX_PAYLOAD_BYTES: usize = 8 * 1024 * 1024;
const REQUEST_TIMEOUT_SECONDS: u64 = 20;
const MAX_ATTEMPTS: u32 = 3;

#[derive(Debug, Error, Clone)]
pub enum FetchError {
    #[error("network request failed after {attempts} attempts: {message}")]
    Network { attempts: u32, message: String },
    #[error("source returned HTTP {status}: {message}")]
    Http { status: u16, message: String },
    #[error("source response was too large")]
    TooLarge,
    #[error("could not read the source response: {0}")]
    Body(String),
}

#[derive(Debug, Clone)]
pub struct FetchedText {
    pub url: String,
    pub body: String,
    pub status: u16,
}

#[derive(Clone)]
pub struct HttpClient {
    client: reqwest::Client,
}

impl HttpClient {
    pub fn new() -> Result<Self, String> {
        let client = reqwest::Client::builder()
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECONDS))
            .connect_timeout(Duration::from_secs(10))
            .user_agent("OpenFinite/0.1.0 (desktop model intelligence)")
            .redirect(reqwest::redirect::Policy::limited(5))
            .build()
            .map_err(|error| format!("could not create HTTP client: {error}"))?;
        Ok(Self { client })
    }

    pub async fn fetch_text(&self, url: &str) -> Result<FetchedText, FetchError> {
        let mut last_error = String::from("unknown error");
        for attempt in 1..=MAX_ATTEMPTS {
            match self
                .client
                .get(url)
                .header("accept", "application/json, text/html, text/markdown, */*")
                .send()
                .await
            {
                Ok(response) => {
                    let status = response.status();
                    if status.is_success() {
                        if response
                            .content_length()
                            .is_some_and(|length| length > MAX_PAYLOAD_BYTES as u64)
                        {
                            return Err(FetchError::TooLarge);
                        }
                        match response.bytes().await {
                            Ok(bytes) => {
                                if bytes.len() > MAX_PAYLOAD_BYTES {
                                    return Err(FetchError::TooLarge);
                                }
                                let body = String::from_utf8_lossy(&bytes).to_string();
                                return Ok(FetchedText {
                                    url: url.to_string(),
                                    body,
                                    status: status.as_u16(),
                                });
                            }
                            Err(error) => {
                                last_error = format!("could not read body: {error}");
                            }
                        }
                    } else if status.as_u16() == 408
                        || status.as_u16() == 429
                        || status.is_server_error()
                    {
                        last_error = format!("HTTP {}", status.as_u16());
                    } else {
                        return Err(FetchError::Http {
                            status: status.as_u16(),
                            message: status
                                .canonical_reason()
                                .unwrap_or("unexpected response")
                                .to_string(),
                        });
                    }
                }
                Err(error) => {
                    last_error = if error.is_timeout() {
                        "request timed out".to_string()
                    } else if error.is_connect() {
                        "could not connect".to_string()
                    } else {
                        "network error".to_string()
                    };
                }
            }

            if attempt < MAX_ATTEMPTS {
                let backoff = Duration::from_millis(500 * (1 << (attempt - 1)));
                tokio::time::sleep(backoff).await;
            }
        }

        Err(FetchError::Network {
            attempts: MAX_ATTEMPTS,
            message: last_error,
        })
    }
}
