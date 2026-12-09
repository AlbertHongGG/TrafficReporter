"""Request parsing and Domain-to-DTO JSON serialization."""

from __future__ import annotations

from typing import Any

from ..domain.models import (
    AiReviewClip,
    AnalysisProfile,
    AnalysisResult,
    Box,
    Candidate,
    Evidence,
    RuntimeStatus,
    Target,
    VehicleCategory,
    infer_vehicle_category,
)


def parse_box(raw: Any) -> Box | None:
    if not isinstance(raw, dict):
        return None
    try:
        return Box(
            x=float(raw["x"]),
            y=float(raw["y"]),
            width=float(raw["width"]),
            height=float(raw["height"]),
        ).clamped()
    except (KeyError, TypeError, ValueError):
        return None


def parse_profile(raw: Any) -> AnalysisProfile:
    if raw in ("fast", "balanced", "precision"):
        return raw
    return "balanced"


def parse_vehicle_category(raw: Any) -> VehicleCategory:
    if raw in ("car", "motorcycle", "commercial", "unknown"):
        return raw
    if isinstance(raw, str):
        return infer_vehicle_category(raw)
    return "unknown"


def serialize_box(box: Box) -> dict[str, float]:
    return {
        "x": round(box.x, 5),
        "y": round(box.y, 5),
        "width": round(box.width, 5),
        "height": round(box.height, 5),
    }


def serialize_target(target: Target) -> dict[str, object]:
    return {
        "id": target.id,
        "label": target.label,
        "confidence": int(target.confidence),
        "timestampMs": int(target.timestamp_ms),
        "box": serialize_box(target.box),
        "thumbnailPath": target.thumbnail_path,
        "track": [
            {"timestampMs": int(tp.timestamp_ms), "box": serialize_box(tp.box)}
            for tp in target.track
        ],
    }


def serialize_candidate(candidate: Candidate) -> dict[str, object]:
    return {
        "plate": candidate.plate,
        "confidence": int(candidate.confidence),
        "supportCount": int(candidate.support_count),
    }


def serialize_evidence(item: Evidence) -> dict[str, object]:
    return {
        "id": item.id,
        "plate": item.plate,
        "confidence": int(item.confidence),
        "timestampMs": int(item.timestamp_ms),
        "imagePath": item.image_path,
    }


def serialize_analysis_result(res: AnalysisResult) -> dict[str, object]:
    return {
        "bestPlate": res.best_plate,
        "confidence": int(res.confidence),
        "candidates": [serialize_candidate(c) for c in res.candidates],
        "evidence": [serialize_evidence(e) for e in res.evidence],
        "updatedTrack": [
            {"timestampMs": int(tp.timestamp_ms), "box": serialize_box(tp.box)}
            for tp in res.updated_track
        ],
    }


def serialize_runtime_status(status: RuntimeStatus) -> dict[str, object]:
    return {
        "ready": status.ready,
        "device": status.device,
        "gpuAvailable": status.gpu_available,
        "yoloModelPresent": status.yolo_model_present,
        "pythonVersion": status.python_version,
        "message": status.message,
    }


def serialize_ai_review_clip(clip: AiReviewClip) -> dict[str, object]:
    return {
        "clipPath": clip.clip_path,
        "targetThumbnailPath": clip.target_thumbnail_path,
        "startMs": int(clip.start_ms),
        "endMs": int(clip.end_ms),
        "frameCount": int(clip.frame_count),
        "track": [
            {"timestampMs": int(tp.timestamp_ms), "box": serialize_box(tp.box)}
            for tp in clip.track
        ],
    }
