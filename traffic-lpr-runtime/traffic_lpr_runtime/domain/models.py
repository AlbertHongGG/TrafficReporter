"""Pure domain entities and value objects (zero framework/JSON/CV dependencies)."""

from __future__ import annotations

from dataclasses import dataclass, field
from typing import Literal

AnalysisProfile = Literal["fast", "balanced", "precision"]
VehicleCategory = Literal["car", "motorcycle", "commercial", "unknown"]


def infer_vehicle_category(label: str | None) -> VehicleCategory:
    if not label:
        return "unknown"
    lowered = label.lower()
    if "motorcycle" in lowered or "scooter" in lowered:
        return "motorcycle"
    if "bus" in lowered or "truck" in lowered:
        return "commercial"
    if "car" in lowered:
        return "car"
    return "unknown"


@dataclass(frozen=True, slots=True)
class Box:
    """Normalized [0, 1] bounding box relative to full video frame."""

    x: float
    y: float
    width: float
    height: float

    def clamped(self) -> "Box":
        x = max(0.0, min(1.0, self.x))
        y = max(0.0, min(1.0, self.y))
        w = max(0.0, min(1.0 - x, self.width))
        h = max(0.0, min(1.0 - y, self.height))
        return Box(x=x, y=y, width=w, height=h)

    @property
    def center(self) -> tuple[float, float]:
        return (self.x + self.width * 0.5, self.y + self.height * 0.5)

    @property
    def area(self) -> float:
        return max(0.0, self.width) * max(0.0, self.height)

    def iou(self, other: "Box") -> float:
        ax2, ay2 = self.x + self.width, self.y + self.height
        bx2, by2 = other.x + other.width, other.y + other.height
        ix1, iy1 = max(self.x, other.x), max(self.y, other.y)
        ix2, iy2 = min(ax2, bx2), min(ay2, by2)
        inter = max(0.0, ix2 - ix1) * max(0.0, iy2 - iy1)
        if inter <= 0.0:
            return 0.0
        union = self.area + other.area - inter
        return inter / union if union > 0.0 else 0.0


@dataclass(frozen=True, slots=True)
class TrackPoint:
    timestamp_ms: int
    box: Box


@dataclass(slots=True)
class Target:
    id: str
    label: str
    confidence: int  # 0..100
    timestamp_ms: int
    box: Box
    thumbnail_path: str | None = None
    track: list[TrackPoint] = field(default_factory=list)


@dataclass(frozen=True, slots=True)
class PlateObservation:
    """Single OCR observation paired with frame clarity metadata."""

    raw_text: str
    confidence: float  # 0.0..1.0
    char_confidences: tuple[float, ...]
    sharpness: float
    timestamp_ms: int
    plate_crop: object | None = None


@dataclass(frozen=True, slots=True)
class Candidate:
    plate: str
    confidence: int  # 0..100
    support_count: int


@dataclass(frozen=True, slots=True)
class Evidence:
    id: str
    plate: str
    confidence: int  # 0..100
    timestamp_ms: int
    image_path: str


@dataclass(frozen=True, slots=True)
class AnalysisResult:
    best_plate: str | None
    confidence: int  # 0..100
    candidates: list[Candidate]
    evidence: list[Evidence]
    updated_track: list[TrackPoint] = field(default_factory=list)


@dataclass(frozen=True, slots=True)
class RuntimeStatus:
    ready: bool
    device: str
    gpu_available: bool
    yolo_model_present: bool
    python_version: str
    message: str


@dataclass(frozen=True, slots=True)
class AiReviewClip:
    clip_path: str
    target_thumbnail_path: str | None
    start_ms: int
    end_ms: int
    frame_count: int
    track: list[TrackPoint] = field(default_factory=list)
