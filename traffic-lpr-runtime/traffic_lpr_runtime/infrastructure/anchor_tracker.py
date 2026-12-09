"""Bidirectional anchor-seeded target tracker with anti-hijack area ratio guards."""

from __future__ import annotations

from typing import Callable, Sequence

from ..domain.contracts import FrameSession, VehicleDetector
from ..domain.models import Box, Target, TrackPoint


def match_adjacent_target(candidates: Sequence[Target], prev_box: Box) -> Box | None:
    """Match a vehicle in an adjacent frame while rejecting huge size jumps or distant cars."""
    if not candidates:
        return None

    ax, ay = prev_box.center
    prev_area = max(1e-5, prev_box.area)
    best_score = -1.0
    best_box: Box | None = None

    for cand in candidates:
        cand_area = max(1e-5, cand.box.area)
        area_ratio = cand_area / prev_area
        if area_ratio < 0.45 or area_ratio > 2.2:
            continue

        iou = prev_box.iou(cand.box)
        cx, cy = cand.box.center
        dist = ((cx - ax) ** 2 + (cy - ay) ** 2) ** 0.5
        if iou < 0.15 and dist > 0.14:
            continue

        size_penalty = abs(1.0 - area_ratio) * 0.35
        score = iou * 2.2 + max(0.0, 1.0 - dist * 4.0) * 0.6 - size_penalty
        if score > best_score:
            best_score = score
            best_box = cand.box

    return best_box


class AnchorTargetTracker:
    """Tracks a selected target backward and forward from its anchor timestamp."""

    def __init__(self, detector: VehicleDetector) -> None:
        self._detector = detector

    def track_bidirectional(
        self,
        session: FrameSession,
        timestamps: Sequence[int],
        anchor_box: Box,
        anchor_timestamp_ms: int,
        check_cancelled: Callable[[], None],
        on_frame: Callable[[int, Box, object, int, int], None],
    ) -> list[TrackPoint]:
        if not timestamps:
            return []

        total = len(timestamps)
        anchor_idx = min(range(total), key=lambda i: abs(timestamps[i] - anchor_timestamp_ms))
        results: dict[int, TrackPoint] = {}
        processed = 0

        # 1. Anchor frame itself (zero drift at anchor)
        check_cancelled()
        anchor_ts = timestamps[anchor_idx]
        anchor_frame = session.read_frame(anchor_ts)
        results[anchor_idx] = TrackPoint(timestamp_ms=anchor_ts, box=anchor_box)
        processed += 1
        on_frame(anchor_ts, anchor_box, anchor_frame, processed, total)

        # 2. Walk backward: anchor -> start
        prev_box = anchor_box
        for idx in range(anchor_idx - 1, -1, -1):
            check_cancelled()
            ts = timestamps[idx]
            frame = session.read_frame(ts)
            candidates = self._detector.detect(frame, ts, conf_threshold=0.22)
            matched = match_adjacent_target(candidates, prev_box)
            if matched is not None:
                prev_box = matched
            results[idx] = TrackPoint(timestamp_ms=ts, box=prev_box)
            processed += 1
            on_frame(ts, prev_box, frame, processed, total)

        # 3. Walk forward: anchor -> end
        prev_box = anchor_box
        for idx in range(anchor_idx + 1, total):
            check_cancelled()
            ts = timestamps[idx]
            frame = session.read_frame(ts)
            candidates = self._detector.detect(frame, ts, conf_threshold=0.22)
            matched = match_adjacent_target(candidates, prev_box)
            if matched is not None:
                prev_box = matched
            results[idx] = TrackPoint(timestamp_ms=ts, box=prev_box)
            processed += 1
            on_frame(ts, prev_box, frame, processed, total)

        return [results[i] for i in range(total)]

    def locate_presence(
        self,
        session: FrameSession,
        anchor_box: Box,
        anchor_timestamp_ms: int,
        step_ms: int,
        check_cancelled: Callable[[], None],
        on_progress: Callable[[int, str], None] | None = None,
    ) -> list[TrackPoint]:
        """Walk backward and forward from anchor until target exits frame (2 consecutive misses)."""
        safe_step = max(250, step_ms)
        duration = session.duration_ms if session.duration_ms > 0 else anchor_timestamp_ms + 30_000
        clamped_anchor = max(0, min(anchor_timestamp_ms, max(0, duration - 1)))

        points: list[TrackPoint] = [TrackPoint(timestamp_ms=clamped_anchor, box=anchor_box)]

        # Walk backward
        prev_box = anchor_box
        misses = 0
        ts = clamped_anchor - safe_step
        while ts >= 0 and len(points) < 360:
            check_cancelled()
            frame = session.read_frame(ts)
            candidates = self._detector.detect(frame, ts, conf_threshold=0.22)
            matched = match_adjacent_target(candidates, prev_box)
            if matched is not None:
                prev_box = matched
                points.append(TrackPoint(timestamp_ms=ts, box=matched))
                misses = 0
            else:
                misses += 1
                if misses >= 2:
                    break
            ts -= safe_step
            if on_progress:
                on_progress(min(30, 10 + len(points) // 2), "Locating target presence...")

        # Walk forward
        prev_box = anchor_box
        misses = 0
        ts = clamped_anchor + safe_step
        while ts < duration and len(points) < 360:
            check_cancelled()
            frame = session.read_frame(ts)
            candidates = self._detector.detect(frame, ts, conf_threshold=0.22)
            matched = match_adjacent_target(candidates, prev_box)
            if matched is not None:
                prev_box = matched
                points.append(TrackPoint(timestamp_ms=ts, box=matched))
                misses = 0
            else:
                misses += 1
                if misses >= 2:
                    break
            ts += safe_step
            if on_progress:
                on_progress(min(45, 25 + len(points) // 2), "Locating target presence...")

        points.sort(key=lambda pt: pt.timestamp_ms)
        return points
