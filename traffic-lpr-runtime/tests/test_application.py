"""Application layer orchestration tests using clean protocol mocks."""

from __future__ import annotations

import pytest

from traffic_lpr_runtime.application.context import CancelledError, ExecutionContext
from traffic_lpr_runtime.application.service import LprService
from traffic_lpr_runtime.domain.models import Box, PlateObservation, RuntimeStatus, Target


class _FakeSession:
    def __init__(self, sharpness_map: dict[int, float]) -> None:
        self._sharpness_map = sharpness_map

    def __enter__(self) -> "_FakeSession":
        return self

    def __exit__(self, *_args: object) -> None:
        return None

    def read_frame(self, timestamp_ms: int) -> dict[str, int]:
        return {"ts": timestamp_ms}

    def sample_timestamps(self, start_ms: int, end_ms: int, count: int) -> list[int]:
        step = max(1, (end_ms - start_ms) // max(1, count - 1))
        return [start_ms + i * step for i in range(count)]

    def crop_and_score(self, frame: object, box: Box, pad_ratio: float = 0.0) -> tuple[object, float]:
        ts = frame["ts"]  # type: ignore[index]
        return ({"crop_ts": ts}, self._sharpness_map.get(ts, 10.0))


class _FakeFrames:
    def __init__(self, sharpness_map: dict[int, float]) -> None:
        self._map = sharpness_map

    def open(self, video_path: str) -> _FakeSession:
        return _FakeSession(self._map)


class _FakeDetector:
    def detect(self, frame: object, timestamp_ms: int, conf_threshold: float = 0.28) -> list[Target]:
        return []

    def track_step(self, frame: object, timestamp_ms: int, anchor: Box) -> Box | None:
        return anchor


class _FakeRecognizer:
    def __init__(self) -> None:
        self.called_timestamps: list[int] = []

    def recognize(self, roi_image: object, timestamp_ms: int, try_enhanced: bool = True) -> list[PlateObservation]:
        self.called_timestamps.append(timestamp_ms)
        return [
            PlateObservation(
                raw_text="AMK0522",
                confidence=0.95,
                char_confidences=(0.95,) * 7,
                sharpness=100.0,
                timestamp_ms=timestamp_ms,
                plate_crop=roi_image,
            )
        ]


class _FakeArtifacts:
    def save_target_thumbnail(self, frame: object, box: Box, key: str) -> str | None:
        return f"thumb_{key}.jpg"

    def save_plate_evidence(self, plate_crop: object, key: str) -> str | None:
        return f"ev_{key}.jpg"


class _FakeProbe:
    def check_status(self) -> RuntimeStatus:
        return RuntimeStatus(True, "cpu", False, True, "3.12", "Ready")


def test_analyze_interval_filters_to_top_k_sharpest_frames() -> None:
    # fast profile samples 8 frames, picks Top-4 sharpest
    sharp_map = {1000 + i * 142: float(i * 10) for i in range(8)}
    recognizer = _FakeRecognizer()
    service = LprService(
        frames=_FakeFrames(sharp_map),
        detector=_FakeDetector(),
        recognizer=recognizer,
        artifacts=_FakeArtifacts(),
        env_probe=_FakeProbe(),
    )

    result = service.analyze_interval("demo.mp4", 1000, 2000, None, profile="fast")
    assert len(recognizer.called_timestamps) == 4
    assert result.best_plate == "AMK-0522"
    assert len(result.evidence) > 0


def test_execution_context_cooperative_cancellation() -> None:
    recognizer = _FakeRecognizer()
    service = LprService(
        frames=_FakeFrames({}),
        detector=_FakeDetector(),
        recognizer=recognizer,
        artifacts=_FakeArtifacts(),
        env_probe=_FakeProbe(),
    )
    ctx = ExecutionContext()
    ctx.cancel_event.set()

    with pytest.raises(CancelledError):
        service.analyze_interval("demo.mp4", 1000, 2000, None, ctx=ctx)
    assert recognizer.called_timestamps == []
