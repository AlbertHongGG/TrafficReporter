"""Core LPR application service depending exclusively on domain contracts."""

from __future__ import annotations

from typing import Sequence

from ..domain.contracts import (
    ArtifactStore,
    EnvironmentProbe,
    FrameSourceFactory,
    PlateRecognizer,
    VehicleDetector,
)
from ..domain.fusion import fuse_observations
from ..domain.models import (
    AnalysisProfile,
    AnalysisResult,
    Box,
    Evidence,
    PlateObservation,
    RuntimeStatus,
    Target,
    TrackPoint,
)
from ..domain.plate_rules import normalize_plate
from .config import resolve_profile_settings
from .context import ExecutionContext


class LprService:
    """Orchestrates scanning, single-frame recognition, and Top-K interval fusion."""

    def __init__(
        self,
        frames: FrameSourceFactory,
        detector: VehicleDetector,
        recognizer: PlateRecognizer,
        artifacts: ArtifactStore,
        env_probe: EnvironmentProbe,
    ) -> None:
        self._frames = frames
        self._detector = detector
        self._recognizer = recognizer
        self._artifacts = artifacts
        self._env_probe = env_probe

    def get_status(self) -> RuntimeStatus:
        return self._env_probe.check_status()

    def scan_targets(
        self,
        video_path: str,
        timestamp_ms: int,
        ctx: ExecutionContext | None = None,
    ) -> list[Target]:
        context = ctx or ExecutionContext()
        context.report("detect", 20, "Scanning vehicles...")
        context.check_cancelled()

        with self._frames.open(video_path) as session:
            frame = session.read_frame(timestamp_ms)
            context.check_cancelled()
            targets = self._detector.detect(frame, timestamp_ms)

            context.report("thumbs", 75, f"Found {len(targets)} target(s)")
            for target in targets:
                context.check_cancelled()
                key = f"{video_path}:{timestamp_ms}:{target.id}"
                target.thumbnail_path = self._artifacts.save_target_thumbnail(frame, target.box, key)
                target.track = [TrackPoint(timestamp_ms=timestamp_ms, box=target.box)]

        context.report("done", 100, "Scan complete")
        return targets

    def analyze_frame(
        self,
        video_path: str,
        timestamp_ms: int,
        roi_box: Box | None,
        profile: AnalysisProfile = "balanced",
        ctx: ExecutionContext | None = None,
    ) -> AnalysisResult:
        context = ctx or ExecutionContext()
        settings = resolve_profile_settings(profile)
        target_box = (roi_box or Box(0.0, 0.0, 1.0, 1.0)).clamped()

        context.report("decode", 20, "Decoding frame...")
        context.check_cancelled()

        with self._frames.open(video_path) as session:
            frame = session.read_frame(timestamp_ms)
            roi_crop, _ = session.crop_and_score(frame, target_box, pad_ratio=0.04)

        context.check_cancelled()
        context.report("ocr", 60, "Reading license plate...")

        observations = list(
            self._recognizer.recognize(roi_crop, timestamp_ms, try_enhanced=settings.try_enhanced)
        )
        context.check_cancelled()

        candidates = fuse_observations(observations)
        evidence = self._build_evidence(video_path, observations, max_items=4)
        best_plate = candidates[0].plate if candidates else None
        best_conf = candidates[0].confidence if candidates else 0

        context.report("done", 100, "Frame analysis complete")
        return AnalysisResult(
            best_plate=best_plate,
            confidence=best_conf,
            candidates=candidates,
            evidence=evidence,
            targets=[],
        )

    def analyze_interval(
        self,
        video_path: str,
        start_ms: int,
        end_ms: int,
        anchor_box: Box | None,
        profile: AnalysisProfile = "balanced",
        ctx: ExecutionContext | None = None,
    ) -> AnalysisResult:
        context = ctx or ExecutionContext()
        settings = resolve_profile_settings(profile)
        current_box = (anchor_box or Box(0.0, 0.0, 1.0, 1.0)).clamped()
        has_anchor = anchor_box is not None and anchor_box.area < 0.95

        context.report("sample", 10, "Sampling interval frames...")
        context.check_cancelled()

        patches: list[tuple[float, int, object]] = []
        track_points: list[TrackPoint] = []

        with self._frames.open(video_path) as session:
            timestamps = session.sample_timestamps(start_ms, end_ms, settings.sample_frames)
            total = max(1, len(timestamps))

            for idx, ts in enumerate(timestamps):
                context.check_cancelled()
                frame = session.read_frame(ts)

                if has_anchor:
                    matched = self._detector.track_step(frame, ts, current_box)
                    if matched is not None:
                        current_box = matched
                    track_points.append(TrackPoint(timestamp_ms=ts, box=current_box))

                patch, sharpness = session.crop_and_score(frame, current_box, pad_ratio=0.05)
                patches.append((sharpness, ts, patch))

                pct = 10 + int(round((idx + 1) / float(total) * 35.0))
                context.report("sample", pct, f"Scoring clarity ({idx + 1}/{total})")

        # Keep only Top-K sharpest frames to avoid motion-blur pollution & speed up OCR
        patches.sort(key=lambda item: item[0], reverse=True)
        top_patches = patches[: settings.top_k_frames]

        observations: list[PlateObservation] = []
        top_total = max(1, len(top_patches))
        for idx, (_, ts, patch) in enumerate(top_patches):
            context.check_cancelled()
            observations.extend(
                self._recognizer.recognize(patch, ts, try_enhanced=settings.try_enhanced)
            )
            pct = 45 + int(round((idx + 1) / float(top_total) * 45.0))
            context.report("ocr", pct, f"Reading sharpest frames ({idx + 1}/{top_total})")

        candidates = fuse_observations(observations)
        evidence = self._build_evidence(video_path, observations, max_items=6)
        best_plate = candidates[0].plate if candidates else None
        best_conf = candidates[0].confidence if candidates else 0

        targets: list[Target] = []
        if has_anchor and track_points:
            targets.append(
                Target(
                    id="tracked-1",
                    label="#1 Tracked",
                    confidence=best_conf if best_conf > 0 else 80,
                    timestamp_ms=track_points[0].timestamp_ms,
                    box=track_points[0].box,
                    track=track_points,
                )
            )

        context.report("done", 100, "Range analysis complete")
        return AnalysisResult(
            best_plate=best_plate,
            confidence=best_conf,
            candidates=candidates,
            evidence=evidence,
            targets=targets,
        )

    def _build_evidence(
        self,
        video_path: str,
        observations: Sequence[PlateObservation],
        max_items: int,
    ) -> list[Evidence]:
        if not observations:
            return []

        ranked = sorted(
            observations,
            key=lambda obs: (obs.confidence, obs.sharpness),
            reverse=True,
        )
        items: list[Evidence] = []
        seen_buckets: set[int] = set()
        for idx, obs in enumerate(ranked):
            if obs.plate_crop is None:
                continue
            bucket = obs.timestamp_ms // 150
            if bucket in seen_buckets and len(items) >= 2:
                continue
            seen_buckets.add(bucket)

            plate_fmt, _ = normalize_plate(obs.raw_text)
            key = f"{video_path}:{obs.timestamp_ms}:{plate_fmt}:{idx}"
            image_path = self._artifacts.save_plate_evidence(obs.plate_crop, key)
            if not image_path:
                continue

            items.append(
                Evidence(
                    id=f"ev-{idx + 1}",
                    plate=plate_fmt or obs.raw_text,
                    confidence=int(round(max(0.0, min(1.0, obs.confidence)) * 100.0)),
                    timestamp_ms=obs.timestamp_ms,
                    image_path=image_path,
                )
            )
            if len(items) >= max_items:
                break
        return items
