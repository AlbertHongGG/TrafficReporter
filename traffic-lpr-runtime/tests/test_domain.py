"""Pure domain tests (zero OpenCV / YOLO / FastALPR dependencies)."""

from __future__ import annotations

from traffic_lpr_runtime.domain.fusion import fuse_observations
from traffic_lpr_runtime.domain.models import Box, PlateObservation
from traffic_lpr_runtime.domain.plate_rules import normalize_plate


def test_normalize_plate_taiwan_formats() -> None:
    assert normalize_plate("amk0522")[0:2] == ("AMK-0522", True)
    assert normalize_plate("AMK-0522")[0:2] == ("AMK-0522", True)
    assert normalize_plate("1234AB")[0:2] == ("1234-AB", True)
    assert normalize_plate("ABCI2O4")[0:2] == ("ABC-1204", True)
    assert normalize_plate("xy 99")[0:2] == ("XY99", False)


def test_box_iou_and_clamping() -> None:
    a = Box(-0.2, 0.2, 0.5, 0.5).clamped()
    assert a == Box(0.0, 0.2, 0.5, 0.5)
    b = Box(0.25, 0.2, 0.5, 0.5)
    assert 0.3 < a.iou(b) < 0.35


def test_fuse_observations_recovers_consensus_plate() -> None:
    obs = [
        PlateObservation("AMK0522", 0.92, (0.95, 0.94, 0.93, 0.90, 0.91, 0.92, 0.94), 120.0, 1000, None),
        PlateObservation("AMK0528", 0.80, (0.90, 0.92, 0.91, 0.88, 0.89, 0.85, 0.55), 95.0, 1200, None),
        PlateObservation("AMK0522", 0.94, (0.96, 0.95, 0.94, 0.92, 0.93, 0.95, 0.96), 140.0, 1400, None),
        PlateObservation("ANX0522", 0.78, (0.88, 0.60, 0.58, 0.89, 0.90, 0.91, 0.92), 80.0, 1600, None),
    ]
    candidates = fuse_observations(obs)
    assert candidates
    assert candidates[0].plate == "AMK-0522"
    assert candidates[0].support_count >= 2
    assert candidates[0].confidence >= 80


def test_fuse_observations_subsumes_truncated_six_char_plate_for_car() -> None:
    obs = [
        PlateObservation("BMY959", 0.98, (0.99, 0.98, 0.97, 0.98, 0.98, 0.98), 110.0, 600, None),
        PlateObservation("BMY959", 0.97, (0.98, 0.97, 0.97, 0.97, 0.97, 0.97), 108.0, 620, None),
        PlateObservation("BMY9591", 0.89, (0.95, 0.94, 0.95, 0.93, 0.92, 0.90, 0.55), 115.0, 700, None),
    ]
    candidates = fuse_observations(obs, vehicle_category="car")
    assert candidates
    assert candidates[0].plate == "BMY-9591"
