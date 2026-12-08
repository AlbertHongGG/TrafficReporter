use crate::domains::export::model::{CompressionPreset, ImageFormat, VideoCodec, VideoFormat};
use crate::domains::media::model::RoiMarker;

pub fn build_image_codec_args(format: ImageFormat, quality: CompressionPreset) -> Vec<String> {
    match format {
        ImageFormat::Jpg => {
            let q = match quality {
                CompressionPreset::High => "2",
                CompressionPreset::Balanced => "3",
                CompressionPreset::Compact => "5",
            };
            vec![
                "-c:v".into(),
                "mjpeg".into(),
                "-q:v".into(),
                q.into(),
                "-pix_fmt".into(),
                "yuvj420p".into(),
            ]
        }
        ImageFormat::Webp => {
            let q = match quality {
                CompressionPreset::High => "92",
                CompressionPreset::Balanced => "85",
                CompressionPreset::Compact => "75",
            };
            vec![
                "-c:v".into(),
                "libwebp".into(),
                "-q:v".into(),
                q.into(),
                "-preset".into(),
                "picture".into(),
            ]
        }
        ImageFormat::Png => vec![
            "-c:v".into(),
            "png".into(),
            "-compression_level".into(),
            "6".into(),
        ],
    }
}

pub fn build_video_codec_args(
    format: VideoFormat,
    codec: VideoCodec,
    quality: CompressionPreset,
    has_audio: bool,
) -> Vec<String> {
    let mut args = match codec {
        VideoCodec::H264 => {
            let crf = match quality {
                CompressionPreset::High => "20",
                CompressionPreset::Balanced => "23",
                CompressionPreset::Compact => "26",
            };
            vec![
                "-c:v".into(),
                "libx264".into(),
                "-preset".into(),
                "slow".into(),
                "-crf".into(),
                crf.into(),
                "-tune".into(),
                "film".into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
            ]
        }
        VideoCodec::H265 => {
            let crf = match quality {
                CompressionPreset::High => "22",
                CompressionPreset::Balanced => "25",
                CompressionPreset::Compact => "28",
            };
            let mut v = vec![
                "-c:v".into(),
                "libx265".into(),
                "-preset".into(),
                "medium".into(),
                "-crf".into(),
                crf.into(),
                "-pix_fmt".into(),
                "yuv420p".into(),
                "-x265-params".into(),
                "no-sao=1:aq-mode=3:psy-rd=1.0:log-level=error".into(),
            ];
            if format == VideoFormat::Mp4 {
                v.extend(["-tag:v".into(), "hvc1".into()]);
            }
            v
        }
        VideoCodec::Av1 => {
            let crf = match quality {
                CompressionPreset::High => "26",
                CompressionPreset::Balanced => "30",
                CompressionPreset::Compact => "34",
            };
            vec![
                "-c:v".into(),
                "libsvtav1".into(),
                "-preset".into(),
                "6".into(),
                "-crf".into(),
                crf.into(),
                "-pix_fmt".into(),
                "yuv420p10le".into(),
                "-svtav1-params".into(),
                "tune=0:enable-variance-boost=1".into(),
            ]
        }
    };

    if has_audio {
        args.extend(["-c:a".into(), "aac".into(), "-b:a".into(), "96k".into()]);
    } else {
        args.push("-an".into());
    }

    if format == VideoFormat::Mp4 {
        args.extend(["-movflags".into(), "+faststart".into()]);
    }

    args
}

pub fn build_marker_drawbox_filters(
    markers: &[RoiMarker],
    width: u32,
    height: u32,
) -> Option<String> {
    if markers.is_empty() || width == 0 || height == 0 {
        return None;
    }

    let thickness = ((height as f64) / 360.0).round().max(2.0) as u32;
    let filters: Vec<String> = markers
        .iter()
        .filter_map(|m| {
            let x = (m.x.clamp(0.0, 1.0) * width as f64).round() as u32;
            let y = (m.y.clamp(0.0, 1.0) * height as f64).round() as u32;
            let w = (m.width.clamp(0.0, 1.0) * width as f64).round() as u32;
            let h = (m.height.clamp(0.0, 1.0) * height as f64).round() as u32;
            if w < 2 || h < 2 {
                return None;
            }
            let clamped_w = w.min(width.saturating_sub(x).max(2));
            let clamped_h = h.min(height.saturating_sub(y).max(2));
            Some(format!(
                "drawbox=x={x}:y={y}:w={clamped_w}:h={clamped_h}:color=#ef4444@0.95:t={thickness}"
            ))
        })
        .collect();

    if filters.is_empty() {
        None
    } else {
        Some(filters.join(","))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn h265_mp4_sets_hvc1_and_faststart_while_mkv_omits_them() {
        let mp4_args = build_video_codec_args(
            VideoFormat::Mp4,
            VideoCodec::H265,
            CompressionPreset::Balanced,
            true,
        );
        assert!(mp4_args.windows(2).any(|w| w == ["-tag:v", "hvc1"]));
        assert!(mp4_args.windows(2).any(|w| w == ["-movflags", "+faststart"]));
        assert!(mp4_args.windows(2).any(|w| w == ["-b:a", "96k"]));

        let mkv_args = build_video_codec_args(
            VideoFormat::Mkv,
            VideoCodec::H265,
            CompressionPreset::Compact,
            false,
        );
        assert!(!mkv_args.windows(2).any(|w| w == ["-tag:v", "hvc1"]));
        assert!(!mkv_args.windows(2).any(|w| w == ["-movflags", "+faststart"]));
        assert!(mkv_args.contains(&"-an".to_string()));
    }

    #[test]
    fn drawbox_scales_normalized_markers_to_source_resolution() {
        let markers = vec![RoiMarker {
            id: "m1".into(),
            x: 0.25,
            y: 0.5,
            width: 0.5,
            height: 0.25,
        }];
        let filter = build_marker_drawbox_filters(&markers, 1920, 1080).unwrap();
        assert_eq!(filter, "drawbox=x=480:y=540:w=960:h=270:color=#ef4444@0.95:t=3");
    }
}
