use laravel::http::client::{self, PendingRequest};
use laravel::notification;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Sends notifications as JSON to the URL returned by the notifiable.
#[derive(Clone, Copy)]
pub struct Webhook;

/// An arbitrary JSON payload and optional HTTP headers for a webhook.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WebhookMessage {
    pub payload: Value,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub headers: Vec<(String, String)>,
}

impl WebhookMessage {
    pub fn new(payload: Value) -> Self {
        Self {
            payload,
            headers: Vec::new(),
        }
    }

    pub fn header(mut self, name: impl Into<String>, value: impl Into<String>) -> Self {
        self.headers.push((name.into(), value.into()));
        self
    }

    fn payload(&self) -> &Value {
        &self.payload
    }
}

#[notification::channel(name = "webhook")]
impl Webhook {
    async fn send(url: String, message: WebhookMessage) -> laravel::Result<()> {
        if url.trim().is_empty() {
            return Ok(());
        }

        Self::request(url, &message).ensure_successful().await?;

        Ok(())
    }
}

impl Webhook {
    fn request(url: String, message: &WebhookMessage) -> PendingRequest {
        client::post(url)
            .redact_url()
            .headers(message.headers.iter().cloned())
            .json(message.payload())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn message_keeps_an_arbitrary_json_payload() {
        let message = WebhookMessage::new(json!({
            "event": "invoice.paid",
            "invoice": { "id": 42 },
            "tags": ["billing", "production"],
        }));

        assert_eq!(
            message.payload,
            json!({
                "event": "invoice.paid",
                "invoice": { "id": 42 },
                "tags": ["billing", "production"],
            })
        );
    }

    #[test]
    fn request_sets_json_content_type_and_custom_headers() {
        let request = Webhook::request(
            "https://example.test/notify".into(),
            &WebhookMessage::new(json!({ "text": "hello" }))
                .header("x-api-key", "test-key")
                .header("content-type", "text/plain"),
        );

        assert_eq!(
            request.header_value("content-type"),
            Some("application/json")
        );
        assert_eq!(request.header_value("x-api-key"), Some("test-key"));
        assert_eq!(
            serde_json::from_slice::<Value>(&request.body_bytes().unwrap()).unwrap(),
            json!({ "text": "hello" })
        );
    }
}
