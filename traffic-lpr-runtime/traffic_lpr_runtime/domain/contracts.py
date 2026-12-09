"""Dependency inversion contracts defining clean boundaries between layers."""

from __future__ import annotations

from contextlib import AbstractContextManager
from typing import Callable, Protocol, Sequence

from .models import Box, PlateObservation, RuntimeStatus, Target, TrackPoint


class FrameSession(AbstractContextManager["FrameSession"], Protocol):
    """Scoped access to decoded frames of a single video file."""

    duration_ms: int

    def read_frame(self, timestamp_ms: int) -> object: ...
    def sample_timestamps(self, start_ms: int, end_ms: int, count: int) -> list[int]: ...
    def crop_and_score(self, frame: object, box: Box, pad_ratio: float = 0.0) -> tuple[object, float]: ...


class FrameSourceFactory(Protocol):
    def open(self, video_path: str) -> FrameSession: ...


class VehicleDetector(Protocol):
    def detect(self, frame: object, timestamp_ms: int, conf_threshold: float = 0.28) -> list[Target]: ...


class TargetTracker(Protocol):
    """Tracks a selected anchor target bidirectionally across sampled timestamps."""

    def track_bidirectional(
        self,
        session: FrameSession,
        timestamps: Sequence[int],
        anchor_box: Box,
        anchor_timestamp_ms: int,
        check_cancelled: Callable[[], None],
        on_frame: Callable[[int, Box, object, int, int], None],
    ) -> list[TrackPoint]: ...

    def locate_presence(
        self,
        session: FrameSession,
        anchor_box: Box,
        anchor_timestamp_ms: int,
        step_ms: int,
        check_cancelled: Callable[[], None],
        on_progress: Callable[[int, str], None] | None = None,
    ) -> list[TrackPoint]: ...


class ReviewClipWriter(Protocol):
    """Encodes a lightweight 1080p/2fps review clip with non-occluding roof marker."""

    def build_review_clip(
        self,
        session: FrameSession,
        track: Sequence[TrackPoint],
        cache_key: str,
        ffmpeg_path: str | None,
        check_cancelled: Callable[[], None],
    ) -> str: ...


class PlateRecognizer(Protocol):
    def recognize(self, roi_image: object, timestamp_ms: int, try_enhanced: bool = True) -> Sequence[PlateObservation]: ...


class ArtifactStore(Protocol):
    def save_target_thumbnail(self, frame: object, box: Box, key: str) -> str | None: ...
    def save_plate_evidence(self, plate_crop: object, key: str) -> str | None: ...


class EnvironmentProbe(Protocol):
    def check_status(self) -> RuntimeStatus: ...
