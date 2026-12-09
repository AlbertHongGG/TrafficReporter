"""Application and tracker orchestration tests using clean protocol mocks."""

from __future__ import annotations

import pytest

from traffic_lpr_runtime.application.context import CancelledError, ExecutionContext
from traffic_lpr_runtime.application.service import LprService
from traffic_lpr_runtime.domain.models import Box, PlateObservation, RuntimeStatus, Target
from traffic_lpr_runtime.infrastructure.anchor_tracker import AnchorTargetTracker, match_adjacent_target


class _FakeSession:
    def __init__(self, sharpness_map: dict[int, float], duration_ms: int = 30000) -> None:
        self._sharpness_map = sharpness_map
        self.duration_ms = duration_ms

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
    def __init__(self, per_ts_targets: dict[int, list[Target]] | None = None) -> None:
        self._per_ts = per_ts_targets or {}

    def detect(self, frame: object, timestamp_ms: int, conf_threshold: float = 0.28) -> list[Target]:
        return self._per_ts.get(timestamp_ms, [])


class _FakeRecognizer:
    def __init__(self) -> None:
        self.called_timestamps: list[int] = []

    def recognize(self, roi_image: object, timestamp_ms: int, try_enhanced: bool = True) -> list[PlateObservation]:
        self.called_timestamps.append(timestamp_ms)
        return [
            PlateObservation("AMK0522", 0.95, (0.95,) * 7, 100.0, timestamp_ms, roi_image),
            # Duplicate same-bucket lower-conf read should be deduplicated out of evidence
            PlateObservation("AMK0522", 0.85, (0.85,) * 7, 90.0, timestamp_ms, roi_image),
        ]


class _FakeArtifacts:
    def save_target_thumbnail(self, frame: object, box: Box, key: str) -> str | None:
        return f"thumb_{key}.jpg"

    def save_plate_evidence(self, plate_crop: object, key: str) -> str | None:
        return f"ev_{key}.jpg"


class _FakeProbe:
    def check_status(self) -> RuntimeStatus:
        return RuntimeStatus(True, "cpu", False, True, "3.12", "Ready")


def test_analyze_interval_filters_to_top_k_sharpest_frames_and_dedups_evidence() -> None:
    sharp_map = {1000 + i * 142: float(i * 10) for i in range(8)}
    detector = _FakeDetector()
    recognizer = _FakeRecognizer()
    service = LprService(
        frames=_FakeFrames(sharp_map),
        detector=detector,
        tracker=AnchorTargetTracker(detector),
        recognizer=recognizer,
        artifacts=_FakeArtifacts(),
        env_probe=_FakeProbe(),
    )

    result = service.analyze_interval("demo.mp4", 1000, 2000, None, profile="fast")
    assert len(recognizer.called_timestamps) == 4
    assert result.best_plate == "AMK-0522"
    # Strictly 1 evidence image per timestamp bucket
    assert len(result.evidence) == 4


def test_match_adjacent_target_rejects_huge_neighbor_car() -> None:
    small_car = Box(0.50, 0.45, 0.14, 0.18)
    huge_white_car = Target("t1", "#1 Car", 95, 500, Box(0.55, 0.35, 0.42, 0.52))
    actual_car3 = Target("t3", "#3 Car", 91, 500, Box(0.49, 0.44, 0.15, 0.19))

    assert match_adjacent_target([huge_white_car], small_car) is None
    assert match_adjacent_target([huge_white_car, actual_car3], small_car) == actual_car3.box


def test_bidirectional_tracking_anchors_from_middle_timestamp() -> None:
    car3_t700 = Box(0.50, 0.45, 0.14, 0.18)
    car3_t400 = Box(0.52, 0.45, 0.14, 0.18)
    car3_t1000 = Box(0.48, 0.45, 0.14, 0.18)
    huge_car1_t400 = Target("t1", "#1 Car", 95, 400, Box(0.55, 0.35, 0.42, 0.52))

    detector = _FakeDetector(
        {
            400: [huge_car1_t400, Target("t3", "#3 Car", 92, 400, car3_t400)],
            1000: [Target("t3", "#3 Car", 93, 1000, car3_t1000)],
        }
    )
    tracker = AnchorTargetTracker(detector)
    session = _FakeSession({})
    visited: list[tuple[int, Box]] = []
    track = tracker.track_bidirectional(
        session=session,
        timestamps=[400, 700, 1000],
        anchor_box=car3_t700,
        anchor_timestamp_ms=700,
        check_cancelled=lambda: None,
        on_frame=lambda ts, box, _f, _d, _t: visited.append((ts, box)),
    )
    # Anchor visited first, then backward (400), then forward (1000)
    assert [ts for ts, _ in visited] == [700, 400, 1000]
    assert [tp.box for tp in track] == [car3_t400, car3_t700, car3_t1000]


def test_execution_context_cooperative_cancellation() -> None:
    detector = _FakeDetector()
    recognizer = _FakeRecognizer()
    service = LprService(
        frames=_FakeFrames({}),
        detector=detector,
        tracker=AnchorTargetTracker(detector),
        recognizer=recognizer,
        artifacts=_FakeArtifacts(),
        env_probe=_FakeProbe(),
    )
    ctx = ExecutionContext()
    ctx.cancel_event.set()

    with pytest.raises(CancelledError):
        service.analyze_interval("demo.mp4", 1000, 2000, None, ctx=ctx)
    assert recognizer.called_timestamps == []


def test_locate_presence_stops_after_consecutive_misses() -> None:
    car_box = Box(0.45, 0.40, 0.16, 0.20)
    per_ts = {
        ts: [Target("t1", "#1 Car", 92, ts, car_box)]
        for ts in (4000, 4500, 5000, 5500, 6000)
    }
    detector = _FakeDetector(per_ts)
    tracker = AnchorTargetTracker(detector)
    session = _FakeSession({}, duration_ms=12000)

    points = tracker.locate_presence(
        session=session,
        anchor_box=car_box,
        anchor_timestamp_ms=5000,
        step_ms=500,
        check_cancelled=lambda: None,
    )
    assert [pt.timestamp_ms for pt in points] == [4000, 4500, 5000, 5500, 6000]
