use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local};
use serde::Serialize;
use serde_json::Value;

use crate::domains::ai::agents::extract_json_slice;
use crate::domains::ai::providers::{GenerateRequest, GenerateResponse, ProviderError, TokenUsage};

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AuditMetadata {
    agent_name: String,
    provider: String,
    model: String,
    status: &'static str,
    started_at: String,
    duration_ms: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    usage: Option<TokenUsage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AuditAttachment {
    kind: &'static str,
    mime_type: String,
    file: String,
    bytes: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AuditRequest {
    system_prompt: String,
    user_prompt: String,
    attachments: Vec<AuditAttachment>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct AuditLogDocument {
    metadata: AuditMetadata,
    request: AuditRequest,
    response: Value,
}

pub struct AgentLogger {
    agent_name: &'static str,
    enabled: bool,
    root_dir: PathBuf,
    max_runs: usize,
}

impl AgentLogger {
    pub fn new(
        agent_name: &'static str,
        enabled: bool,
        root_dir: Option<PathBuf>,
        max_runs: usize,
    ) -> Self {
        Self {
            agent_name,
            enabled,
            root_dir: root_dir.unwrap_or_else(default_logs_root),
            max_runs,
        }
    }

    pub fn info(&self, message: &str) {
        log::info!("[agent:{}] {message}", self.agent_name);
    }

    pub fn warn(&self, message: &str) {
        log::warn!("[agent:{}] {message}", self.agent_name);
    }

    pub fn record_call(
        &self,
        provider_name: &str,
        model: &str,
        started_at: DateTime<Local>,
        duration_ms: u64,
        request: &GenerateRequest,
        outcome: &Result<GenerateResponse, ProviderError>,
    ) {
        if !self.enabled {
            return;
        }
        if let Err(err) = self.write_audit_bundle(
            provider_name,
            model,
            started_at,
            duration_ms,
            request,
            outcome,
        ) {
            self.warn(&format!("Failed writing AI audit log: {err}"));
        }
    }

    fn write_audit_bundle(
        &self,
        provider_name: &str,
        model: &str,
        started_at: DateTime<Local>,
        duration_ms: u64,
        request: &GenerateRequest,
        outcome: &Result<GenerateResponse, ProviderError>,
    ) -> std::io::Result<()> {
        fs::create_dir_all(&self.root_dir)?;

        let base_name = format!("{}_{}", started_at.format("%Y%m%d_%H%M%S"), self.agent_name);
        let (run_name, run_dir) = allocate_unique_run_dir(&self.root_dir, &base_name)?;
        let media_dir = run_dir.join("media");

        let mut attachments = Vec::new();
        for (idx, img) in request.images.iter().enumerate() {
            if let Some(att) = copy_attachment(&img.path, &img.mime_type, "image", idx, &media_dir) {
                attachments.push(att);
            }
        }
        if let Some(video) = &request.video {
            if let Some(att) = copy_attachment(&video.path, &video.mime_type, "video", 0, &media_dir) {
                attachments.push(att);
            }
        }

        let (status, usage, error, response_val) = match outcome {
            Ok(resp) => {
                let json_slice = extract_json_slice(&resp.text);
                let parsed = serde_json::from_str::<Value>(json_slice)
                    .unwrap_or_else(|_| Value::String(resp.text.clone()));
                ("ok", resp.usage.clone(), None, parsed)
            }
            Err(err) => ("error", None, Some(err.to_string()), Value::Null),
        };

        let doc = AuditLogDocument {
            metadata: AuditMetadata {
                agent_name: self.agent_name.to_string(),
                provider: provider_name.to_string(),
                model: model.to_string(),
                status,
                started_at: started_at.to_rfc3339(),
                duration_ms,
                usage,
                error,
            },
            request: AuditRequest {
                system_prompt: request.system_prompt.clone(),
                user_prompt: request.user_prompt.clone(),
                attachments,
            },
            response: response_val,
        };

        let json_path = run_dir.join(format!("{run_name}.json"));
        let file = fs::File::create(json_path)?;
        serde_json::to_writer_pretty(file, &doc)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;

        if self.max_runs > 0 {
            prune_old_runs(&self.root_dir, self.max_runs);
        }

        Ok(())
    }
}

fn default_logs_root() -> PathBuf {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let root = if cwd.ends_with("src-tauri") {
        cwd.parent().unwrap_or(&cwd).to_path_buf()
    } else {
        cwd
    };
    root.join(".runtime").join("logs")
}

fn allocate_unique_run_dir(root: &Path, base_name: &str) -> std::io::Result<(String, PathBuf)> {
    let primary = root.join(base_name);
    if !primary.exists() {
        fs::create_dir_all(&primary)?;
        return Ok((base_name.to_string(), primary));
    }
    for suffix in 2..=99 {
        let candidate_name = format!("{base_name}_{suffix:02}");
        let candidate_dir = root.join(&candidate_name);
        if !candidate_dir.exists() {
            fs::create_dir_all(&candidate_dir)?;
            return Ok((candidate_name, candidate_dir));
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "Exhausted audit log directory suffixes",
    ))
}

fn copy_attachment(
    src_path: &Path,
    mime_type: &str,
    kind: &'static str,
    index: usize,
    media_dir: &Path,
) -> Option<AuditAttachment> {
    if !src_path.exists() {
        return None;
    }
    fs::create_dir_all(media_dir).ok()?;

    let orig_name = src_path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("attachment.bin");
    let dest_name = format!("{kind}_{index:02}_{orig_name}");
    let dest_path = media_dir.join(&dest_name);
    let bytes = fs::copy(src_path, &dest_path).ok()?;

    Some(AuditAttachment {
        kind,
        mime_type: mime_type.to_string(),
        file: format!("media/{dest_name}"),
        bytes,
    })
}

fn prune_old_runs(root: &Path, max_runs: usize) {
    let Ok(entries) = fs::read_dir(root) else {
        return;
    };
    let mut dirs: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.is_dir())
        .collect();
    if dirs.len() <= max_runs {
        return;
    }
    // Directory names start with YYYYMMDD_HHMMSS_, so lexicographical sort = chronological order
    dirs.sort();
    let excess = dirs.len() - max_runs;
    for stale in dirs.into_iter().take(excess) {
        let _ = fs::remove_dir_all(stale);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domains::ai::providers::{ImageInput, MediaResolution};

    #[test]
    fn audit_logger_writes_folder_parsed_json_media_and_prunes_old_runs() {
        let root = std::env::temp_dir().join("traffic_ai_audit_logger_test");
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();

        let sample_img = root.join("sample_frame.jpg");
        fs::write(&sample_img, b"fake-jpeg-bytes").unwrap();

        let req = GenerateRequest {
            system_prompt: "sys".into(),
            user_prompt: "usr".into(),
            images: vec![ImageInput {
                path: sample_img.clone(),
                mime_type: "image/jpeg".into(),
            }],
            video: None,
            media_resolution: MediaResolution::High,
            json_mode: true,
            temperature: 0.1,
            max_output_tokens: 1024,
        };

        let logger = AgentLogger::new("video_event_locator", true, Some(root.clone()), 2);

        // 1. Success with fenced JSON response
        let ok_res = Ok(GenerateResponse {
            text: "```json\n{\"events\":[{\"title\":\"違規\"}]}\n```".into(),
            usage: Some(TokenUsage {
                prompt_tokens: 100,
                completion_tokens: 25,
                total_tokens: 125,
            }),
        });
        logger.record_call("google-ai-studio", "gemini-3.5-flash-lite", Local::now(), 412, &req, &ok_res);

        // 2. Failure call
        let err_res = Err(ProviderError::Api("HTTP 429 quota".into()));
        logger.record_call("google-ai-studio", "gemini-3.5-flash-lite", Local::now(), 88, &req, &err_res);

        // 3. Third call should prune oldest so only 2 run folders remain
        logger.record_call("google-ai-studio", "gemini-3.5-flash-lite", Local::now(), 150, &req, &ok_res);

        let run_dirs: Vec<PathBuf> = fs::read_dir(&root)
            .unwrap()
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.is_dir())
            .collect();
        assert_eq!(run_dirs.len(), 2);

        let newest = run_dirs.iter().max().unwrap();
        let folder_name = newest.file_name().unwrap().to_str().unwrap();
        let json_path = newest.join(format!("{folder_name}.json"));
        assert!(json_path.exists());
        assert!(newest.join("media").join("image_00_sample_frame.jpg").exists());

        let doc: Value = serde_json::from_str(&fs::read_to_string(json_path).unwrap()).unwrap();
        assert_eq!(doc["metadata"]["status"], "ok");
        assert_eq!(doc["metadata"]["durationMs"], 150);
        assert_eq!(doc["metadata"]["usage"]["totalTokens"], 125);
        // Provider-specific params must NOT appear
        assert!(doc["request"].get("temperature").is_none());
        assert!(doc["request"].get("mediaResolution").is_none());
        // Response is a real JSON object, not an escaped string
        assert_eq!(doc["response"]["events"][0]["title"], "違規");

        let _ = fs::remove_dir_all(&root);
    }
}
