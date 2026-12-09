use std::fs;
use std::path::Path;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine;
use reqwest::Client;
use serde_json::{json, Value};

use crate::domains::ai::providers::{
    AiProvider, GenerateRequest, GenerateResponse, MediaResolution, ProviderError, TokenUsage,
};

const INLINE_SIZE_LIMIT_BYTES: u64 = 15 * 1024 * 1024;

pub struct GoogleAiStudioProvider {
    model: String,
    api_key: String,
    client: Client,
}

impl GoogleAiStudioProvider {
    pub fn new(model: String, api_key: String) -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(180))
            .build()
            .unwrap_or_else(|_| Client::new());
        Self {
            model,
            api_key,
            client,
        }
    }

    async fn upload_large_file(&self, path: &Path, mime_type: &str) -> Result<(String, String), ProviderError> {
        let bytes = fs::read(path)?;
        let len = bytes.len();

        let start_res = self
            .client
            .post("https://generativelanguage.googleapis.com/upload/v1beta/files")
            .header("x-goog-api-key", &self.api_key)
            .header("X-Goog-Upload-Protocol", "resumable")
            .header("X-Goog-Upload-Command", "start")
            .header("X-Goog-Upload-Header-Content-Length", len.to_string())
            .header("X-Goog-Upload-Header-Content-Type", mime_type)
            .json(&json!({ "file": { "display_name": "traffic_review_clip" } }))
            .send()
            .await?;

        if !start_res.status().is_success() {
            let status = start_res.status();
            let body = start_res.text().await.unwrap_or_default();
            return Err(ProviderError::Api(format!("Upload init {status}: {body}")));
        }

        let upload_url = start_res
            .headers()
            .get("x-goog-upload-url")
            .and_then(|v| v.to_str().ok())
            .ok_or_else(|| ProviderError::Api("Missing x-goog-upload-url header".to_string()))?
            .to_string();

        let finalize_res = self
            .client
            .post(&upload_url)
            .header("Content-Length", len.to_string())
            .header("X-Goog-Upload-Offset", "0")
            .header("X-Goog-Upload-Command", "upload, finalize")
            .body(bytes)
            .send()
            .await?;

        let status = finalize_res.status();
        let meta: Value = finalize_res.json().await?;
        if !status.is_success() {
            return Err(ProviderError::Api(format!("Upload finalize {status}: {meta}")));
        }

        let file_obj = meta
            .get("file")
            .ok_or_else(|| ProviderError::Api("Missing file object in upload response".to_string()))?;
        let uri = file_obj
            .get("uri")
            .and_then(|v| v.as_str())
            .ok_or_else(|| ProviderError::Api("Missing file.uri".to_string()))?
            .to_string();
        let name = file_obj
            .get("name")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();

        // Wait until Google finishes indexing the uploaded MP4
        if !name.is_empty() {
            for _ in 0..30 {
                let state = file_obj
                    .get("state")
                    .and_then(|v| v.as_str())
                    .unwrap_or("ACTIVE");
                if state == "ACTIVE" {
                    break;
                }
                tokio::time::sleep(Duration::from_millis(800)).await;
                let poll = self
                    .client
                    .get(format!("https://generativelanguage.googleapis.com/v1beta/{name}"))
                    .header("x-goog-api-key", &self.api_key)
                    .send()
                    .await?;
                if let Ok(poll_json) = poll.json::<Value>().await {
                    let s = poll_json
                        .get("state")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if s == "ACTIVE" {
                        break;
                    }
                    if s == "FAILED" {
                        return Err(ProviderError::Api("Remote video processing failed".to_string()));
                    }
                }
            }
        }

        Ok((uri, name))
    }

    async fn delete_remote_file(&self, file_name: &str) {
        if file_name.is_empty() {
            return;
        }
        let _ = self
            .client
            .delete(format!("https://generativelanguage.googleapis.com/v1beta/{file_name}"))
            .header("x-goog-api-key", &self.api_key)
            .send()
            .await;
    }
}

#[async_trait]
impl AiProvider for GoogleAiStudioProvider {
    fn name(&self) -> &'static str {
        "google-ai-studio"
    }

    fn model(&self) -> &str {
        &self.model
    }

    async fn generate(&self, request: &GenerateRequest) -> Result<GenerateResponse, ProviderError> {
        let mut parts: Vec<Value> = Vec::new();
        let mut uploaded_name: Option<String> = None;

        for img in &request.images {
            let raw = fs::read(&img.path)?;
            let encoded = base64::engine::general_purpose::STANDARD.encode(raw);
            parts.push(json!({
                "inline_data": {
                    "mime_type": img.mime_type,
                    "data": encoded
                }
            }));
        }

        if let Some(video) = &request.video {
            let meta = fs::metadata(&video.path)?;
            if meta.len() < INLINE_SIZE_LIMIT_BYTES {
                let raw = fs::read(&video.path)?;
                let encoded = base64::engine::general_purpose::STANDARD.encode(raw);
                parts.push(json!({
                    "inline_data": {
                        "mime_type": video.mime_type,
                        "data": encoded
                    }
                }));
            } else {
                let (uri, remote_name) = self.upload_large_file(&video.path, &video.mime_type).await?;
                uploaded_name = Some(remote_name);
                parts.push(json!({
                    "file_data": {
                        "mime_type": video.mime_type,
                        "file_uri": uri
                    }
                }));
            }
        }

        parts.push(json!({ "text": request.user_prompt }));

        let payload = build_generate_payload(request, parts);
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent",
            self.model
        );

        let res = self
            .client
            .post(&url)
            .header("x-goog-api-key", &self.api_key)
            .json(&payload)
            .send()
            .await;

        if let Some(remote_name) = uploaded_name.as_deref() {
            self.delete_remote_file(remote_name).await;
        }

        let response = res?;
        let status = response.status();
        let body: Value = response.json().await?;
        if !status.is_success() {
            let msg = body
                .pointer("/error/message")
                .and_then(|v| v.as_str())
                .map(str::to_string)
                .unwrap_or_else(|| body.to_string());
            return Err(ProviderError::Api(format!("HTTP {status}: {msg}")));
        }

        let text = extract_candidate_text(&body)
            .ok_or_else(|| ProviderError::Api("Empty response from Gemini API".to_string()))?;
        let usage = extract_usage_metadata(&body);

        Ok(GenerateResponse { text, usage })
    }
}

pub fn build_generate_payload(request: &GenerateRequest, parts: Vec<Value>) -> Value {
    let res_str = match request.media_resolution {
        MediaResolution::Low => "MEDIA_RESOLUTION_LOW",
        MediaResolution::Medium => "MEDIA_RESOLUTION_MEDIUM",
        MediaResolution::High => "MEDIA_RESOLUTION_HIGH",
    };

    let mut gen_config = json!({
        "temperature": request.temperature,
        "maxOutputTokens": request.max_output_tokens,
        "mediaResolution": res_str,
    });
    if request.json_mode {
        gen_config["responseMimeType"] = json!("application/json");
    }

    json!({
        "system_instruction": {
            "parts": [{ "text": request.system_prompt }]
        },
        "contents": [{
            "role": "user",
            "parts": parts
        }],
        "generationConfig": gen_config
    })
}

fn extract_candidate_text(body: &Value) -> Option<String> {
    let parts = body.pointer("/candidates/0/content/parts")?.as_array()?;
    let mut out = String::new();
    for part in parts {
        if let Some(t) = part.get("text").and_then(|v| v.as_str()) {
            out.push_str(t);
        }
    }
    if out.trim().is_empty() {
        None
    } else {
        Some(out)
    }
}

fn extract_usage_metadata(body: &Value) -> Option<TokenUsage> {
    let meta = body.get("usageMetadata")?;
    let prompt_tokens = meta.get("promptTokenCount").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
    let completion_tokens = meta
        .get("candidatesTokenCount")
        .and_then(|v| v.as_u64())
        .unwrap_or(0) as u32;
    let total_tokens = meta
        .get("totalTokenCount")
        .and_then(|v| v.as_u64())
        .unwrap_or((prompt_tokens + completion_tokens) as u64) as u32;
    Some(TokenUsage {
        prompt_tokens,
        completion_tokens,
        total_tokens,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_gemini_payload_with_json_mode_and_resolution() {
        let req = GenerateRequest {
            system_prompt: "sys".into(),
            user_prompt: "usr".into(),
            images: vec![],
            video: None,
            media_resolution: MediaResolution::Medium,
            json_mode: true,
            temperature: 0.1,
            max_output_tokens: 2048,
        };
        let payload = build_generate_payload(&req, vec![json!({ "text": "usr" })]);
        assert_eq!(
            payload.pointer("/generationConfig/mediaResolution").and_then(|v| v.as_str()),
            Some("MEDIA_RESOLUTION_MEDIUM")
        );
        assert_eq!(
            payload.pointer("/generationConfig/responseMimeType").and_then(|v| v.as_str()),
            Some("application/json")
        );
    }
}
