"""Dependency inversion contracts defining clean boundaries between layers."""

from __future__ import annotations

from contextlib import AbstractContextManager
from typing import Protocol, Sequence

from .models import Box, PlateObservation, RuntimeStatus, Target


class FrameSession(AbstractContextManager["FrameSession"], Protocol):
    """Scoped access to decoded frames of a single video file."""

    def read_frame(self, timestamp_ms: int) -> object: ...
    def sample_timestamps(self, start_ms: int, end_ms: int, count: int) -> list[int]: ...
    def crop_and_score(self, frame: object, box: Box, pad_ratio: float = 0.0) -> tuple[object, float]: ...


class FrameSourceFactory(Protocol):
    def open(self, video_path: str) -> FrameSession: ...


class VehicleDetector(Protocol):
    def detect(self, frame: object, timestamp_ms: int, conf_threshold: float = 0.28) -> list[Target]: ...
    def track_step(self, frame: object, timestamp_ms: int, anchor: Box) -> Box | None: ...


class PlateRecognizer(Protocol):
    def recognize(self, roi_image: object, timestamp_ms: int, try_enhanced: bool = True) -> Sequence[PlateObservation]: ...


class ArtifactStore(Protocol):
    def save_target_thumbnail(self, frame: object, box: Box, key: str) -> str | None: ...
    def save_plate_evidence(self, plate_crop: object, key: str) -> str | None: ...


class EnvironmentProbe(Protocol):
    def check_status(self) -> RuntimeStatus: ...
