use std::sync::Arc;

use crate::domains::ai::config::AiSettings;
use crate::domains::ai::providers::google_ai_studio::GoogleAiStudioProvider;
use crate::domains::ai::providers::{AiProvider, ProviderError};

pub struct ProviderRegistry;

impl ProviderRegistry {
    pub fn create(
        provider_type: &str,
        model: &str,
        settings: &AiSettings,
    ) -> Result<Arc<dyn AiProvider>, ProviderError> {
        match provider_type.to_ascii_lowercase().as_str() {
            "google-ai-studio" | "gemini" | "google" => {
                let api_key = settings.api_key.as_deref().unwrap_or("").trim();
                if api_key.is_empty() {
                    return Err(ProviderError::Config(
                        "Missing GEMINI_API_KEY in environment or .env".to_string(),
                    ));
                }
                Ok(Arc::new(GoogleAiStudioProvider::new(
                    model.to_string(),
                    api_key.to_string(),
                )))
            }
            other => Err(ProviderError::Config(format!(
                "Unsupported AI provider: '{other}'"
            ))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_missing_api_key_cleanly() {
        let settings = AiSettings::default();
        let err = match ProviderRegistry::create("google-ai-studio", "gemini-3.5-flash-lite", &settings) {
            Err(e) => e,
            Ok(_) => panic!("expected missing key error"),
        };
        assert!(err.to_string().contains("GEMINI_API_KEY"));
    }
}
