use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum VideoFormat {
    Mp4,
    Mkv,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ImageFormat {
    Jpg,
    Webp,
    Png,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum VideoCodec {
    H264,
    H265,
    Av1,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum CompressionPreset {
    High,
    Balanced,
    Compact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub enum ResolutionCap {
    Original,
    P2160,
    P1440,
    P1080,
    P720,
    P480,
}

impl ResolutionCap {
    pub fn max_height(self) -> Option<u32> {
        match self {
            ResolutionCap::Original => None,
            ResolutionCap::P2160 => Some(2160),
            ResolutionCap::P1440 => Some(1440),
            ResolutionCap::P1080 => Some(1080),
            ResolutionCap::P720 => Some(720),
            ResolutionCap::P480 => Some(480),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct FrameExportRequest {
    pub file_id: String,
    pub output_path: String,
    pub format: ImageFormat,
    pub quality: CompressionPreset,
    pub include_markers: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct VideoExportRequest {
    pub file_id: String,
    pub output_path: String,
    pub format: VideoFormat,
    pub codec: VideoCodec,
    pub quality: CompressionPreset,
    pub resolution: ResolutionCap,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult {
    pub output_path: String,
    pub bytes_written: u32,
}
