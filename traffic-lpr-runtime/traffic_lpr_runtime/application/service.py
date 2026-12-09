"""Core LPR application service depending exclusively on domain contracts."""

from __future__ import annotations

from typing import Sequence

from ..domain.contracts import (
    ArtifactStore,
    EnvironmentProbe,
    FrameSourceFactory,
    PlateRecognizer,
    ReviewClipWriter,
    TargetTracker,
    VehicleDetector,
)
from ..domain.fusion import fuse_observations
from ..domain.models import (
    AiReviewClip,
    AnalysisProfile,
    AnalysisResult,
    Box,
    Evidence,
    PlateObservation,
    RuntimeStatus,
    Target,
    TrackPoint,
    VehicleCategory,
)
from ..domain.plate_rules import normalize_plate
from .config import resolve_profile_settings
from .context import ExecutionContext


class LprService:
    """Orchestrates scanning, single-frame recognition, and bidirectional interval fusion."""

    def __init__(
        self,
        frames: FrameSourceFactory,
        detector: VehicleDetector,
        tracker: TargetTracker,
        recognizer: PlateRecognizer,
        artifacts: ArtifactStore,
        env_probe: EnvironmentProbe,
        review_writer: ReviewClipWriter | None = None,
    ) -> None:
        self._frames = frames
        self._detector = detector
        self._tracker = tracker
        self._recognizer = recognizer
        self._artifacts = artifacts
        self._env_probe = env_probe
        self._review_writer = review_writer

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
        vehicle_category: VehicleCategory = "unknown",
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

        candidates = fuse_observations(observations, vehicle_category=vehicle_category)
        evidence = self._build_evidence(video_path, observations, vehicle_category, max_items=4)
        best_plate = candidates[0].plate if candidates else None
        best_conf = candidates[0].confidence if candidates else 0

        context.report("done", 100, "Frame analysis complete")
        return AnalysisResult(
            best_plate=best_plate,
            confidence=best_conf,
            candidates=candidates,
            evidence=evidence,
            updated_track=[],
        )

    def analyze_interval(
        self,
        video_path: str,
        start_ms: int,
        end_ms: int,
        anchor_box: Box | None,
        anchor_timestamp_ms: int | None = None,
        profile: AnalysisProfile = "balanced",
        vehicle_category: VehicleCategory = "unknown",
        ctx: ExecutionContext | None = None,
    ) -> AnalysisResult:
        context = ctx or ExecutionContext()
        settings = resolve_profile_settings(profile)
        has_anchor = anchor_box is not None and anchor_box.area < 0.95
        effective_anchor = (anchor_box or Box(0.0, 0.0, 1.0, 1.0)).clamped()
        effective_anchor_ts = anchor_timestamp_ms if anchor_timestamp_ms is not None else start_ms

        context.report("sample", 10, "Sampling interval frames...")
        context.check_cancelled()

        patches: list[tuple[float, int, object]] = []
        updated_track: list[TrackPoint] = []

        with self._frames.open(video_path) as session:
            timestamps = session.sample_timestamps(start_ms, end_ms, settings.sample_frames)
            # Ensure anchor timestamp is included when it falls inside [start_ms, end_ms]
            if has_anchor and start_ms <= effective_anchor_ts <= end_ms:
                if all(abs(t - effective_anchor_ts) > 25 for t in timestamps):
                    timestamps.append(effective_anchor_ts)
                    timestamps.sort()

            if has_anchor:
                def on_tracked_frame(ts: int, box: Box, frame: object, done: int, total: int) -> None:
                    patch, sharpness = session.crop_and_score(frame, box, pad_ratio=0.05)
                    patches.append((sharpness, ts, patch))
                    pct = 10 + int(round(done / float(max(1, total)) * 35.0))
                    context.report("sample", pct, f"Tracking & scoring ({done}/{total})")

                updated_track = self._tracker.track_bidirectional(
                    session=session,
                    timestamps=timestamps,
                    anchor_box=effective_anchor,
                    anchor_timestamp_ms=effective_anchor_ts,
                    check_cancelled=context.check_cancelled,
                    on_frame=on_tracked_frame,
                )
            else:
                total = max(1, len(timestamps))
                for idx, ts in enumerate(timestamps):
                    context.check_cancelled()
                    frame = session.read_frame(ts)
                    patch, sharpness = session.crop_and_score(frame, effective_anchor, pad_ratio=0.05)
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

        candidates = fuse_observations(observations, vehicle_category=vehicle_category)
        evidence = self._build_evidence(video_path, observations, vehicle_category, max_items=6)
        best_plate = candidates[0].plate if candidates else None
        best_conf = candidates[0].confidence if candidates else 0

        context.report("done", 100, "Range analysis complete")
        return AnalysisResult(
            best_plate=best_plate,
            confidence=best_conf,
            candidates=candidates,
            evidence=evidence,
            updated_track=updated_track,
        )

    def prepare_ai_clip(
        self,
        video_path: str,
        anchor_box: Box,
        anchor_timestamp_ms: int,
        ffmpeg_path: str | None = None,
        step_ms: int = 500,
        ctx: ExecutionContext | None = None,
    ) -> AiReviewClip:
        if self._review_writer is None:
            raise RuntimeError("ReviewClipWriter is not configured")

        context = ctx or ExecutionContext()
        context.report("presence", 10, "Locating target appearance window...")
        context.check_cancelled()

        with self._frames.open(video_path) as session:
            track = self._tracker.locate_presence(
                session=session,
                anchor_box=anchor_box.clamped(),
                anchor_timestamp_ms=anchor_timestamp_ms,
                step_ms=step_ms,
                check_cancelled=context.check_cancelled,
                on_progress=lambda pct, msg: context.report("presence", pct, msg),
            )
            context.check_cancelled()
            context.report("encode", 60, "Encoding 1080p review clip...")

            anchor_frame = session.read_frame(anchor_timestamp_ms)
            thumb_key = f"ai_ref:{video_path}:{anchor_timestamp_ms}"
            thumb_path = self._artifacts.save_target_thumbnail(anchor_frame, anchor_box.clamped(), thumb_key)

            clip_key = f"ai_clip:{video_path}:{track[0].timestamp_ms}:{track[-1].timestamp_ms}:{len(track)}"
            clip_path = self._review_writer.build_review_clip(
                session=session,
                track=track,
                cache_key=clip_key,
                ffmpeg_path=ffmpeg_path,
                check_cancelled=context.check_cancelled,
            )

        context.report("done", 100, "Review clip ready")
        return AiReviewClip(
            clip_path=clip_path,
            target_thumbnail_path=thumb_path,
            start_ms=track[0].timestamp_ms,
            end_ms=track[-1].timestamp_ms,
            frame_count=len(track),
            track=track,
        )

    def _build_evidence(
        self,
        video_path: str,
        observations: Sequence[PlateObservation],
        vehicle_category: VehicleCategory,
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
            # Strictly keep at most 1 evidence image per 150ms bucket
            bucket = obs.timestamp_ms // 150
            if bucket in seen_buckets:
                continue
            seen_buckets.add(bucket)

            plate_fmt, _, _ = normalize_plate(obs.raw_text, vehicle_category)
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
