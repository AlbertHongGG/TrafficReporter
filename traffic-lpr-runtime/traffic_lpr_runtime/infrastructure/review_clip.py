"""Encodes native-resolution (up to 1080p) 2fps H.264 review clips with floating roof marker."""

from __future__ import annotations

import hashlib
import subprocess
import sys
from pathlib import Path
from typing import Callable, Sequence

import cv2
import numpy as np

from ..domain.contracts import FrameSession
from ..domain.models import Box, TrackPoint
from .runtime_env import default_cache_dir


def draw_floating_roof_marker(frame: np.ndarray, box: Box) -> None:
    """Draw a small high-contrast floating downward triangle above the vehicle roof (zero occlusion)."""
    h, w = frame.shape[:2]
    cx = int(round((box.x + box.width * 0.5) * w))
    top_y = int(round(box.y * h))

    # Place marker 8..16px above the vehicle box without overlapping taillights or wheels
    tip_y = max(14, top_y - 6)
    half_w = max(7, min(12, w // 140))
    tri_h = max(9, min(14, h // 90))
    base_y = max(2, tip_y - tri_h)

    pts = np.array(
        [[cx - half_w, base_y], [cx + half_w, base_y], [cx, tip_y]],
        dtype=np.int32,
    )
    # Dark outer stroke + warm gold fill for instant contrast against sky or road
    cv2.polylines(frame, [pts], isClosed=True, color=(10, 10, 14), thickness=3, lineType=cv2.LINE_AA)
    cv2.fillPoly(frame, [pts], color=(55, 175, 212), lineType=cv2.LINE_AA)


def _normalize_frame_size(frame: np.ndarray) -> np.ndarray:
    h, w = frame.shape[:2]
    if h > 1080:
        scale = 1080.0 / float(h)
        w = int(round(w * scale))
        h = 1080
    # H.264 yuv420p requires even dimensions
    even_w = max(2, w - (w % 2))
    even_h = max(2, h - (h % 2))
    if even_w != frame.shape[1] or even_h != frame.shape[0]:
        return cv2.resize(frame, (even_w, even_h), interpolation=cv2.INTER_AREA)
    return frame


class FfmpegReviewClipWriter:
    def __init__(self, cache_dir: Path | None = None) -> None:
        self._cache_dir = cache_dir or default_cache_dir()

    def build_review_clip(
        self,
        session: FrameSession,
        track: Sequence[TrackPoint],
        cache_key: str,
        ffmpeg_path: str | None,
        check_cancelled: Callable[[], None],
    ) -> str:
        if not track:
            raise ValueError("Cannot build review clip from empty track")

        self._cache_dir.mkdir(parents=True, exist_ok=True)
        digest = hashlib.sha1(cache_key.encode("utf-8")).hexdigest()[:12]
        out_path = self._cache_dir / f"ai_review_{digest}.mp4"

        first_raw = session.read_frame(track[0].timestamp_ms)
        first_arr = _normalize_frame_size(first_raw)  # type: ignore[arg-type]
        out_h, out_w = first_arr.shape[:2]

        ffmpeg_exe = ffmpeg_path or "ffmpeg"
        creationflags = 0x08000000 if sys.platform == "win32" else 0
        cmd = [
            ffmpeg_exe,
            "-y",
            "-hide_banner",
            "-loglevel",
            "error",
            "-f",
            "rawvideo",
            "-vcodec",
            "rawvideo",
            "-pix_fmt",
            "bgr24",
            "-s",
            f"{out_w}x{out_h}",
            "-r",
            "2",
            "-i",
            "-",
            "-an",
            "-c:v",
            "libx264",
            "-preset",
            "fast",
            "-crf",
            "27",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            str(out_path),
        ]

        proc = subprocess.Popen(
            cmd,
            stdin=subprocess.PIPE,
            stdout=subprocess.DEVNULL,
            stderr=subprocess.PIPE,
            creationflags=creationflags,
        )
        assert proc.stdin is not None

        try:
            for idx, pt in enumerate(track):
                check_cancelled()
                raw = first_raw if idx == 0 else session.read_frame(pt.timestamp_ms)
                frame = _normalize_frame_size(raw).copy()  # type: ignore[arg-type]
                draw_floating_roof_marker(frame, pt.box)
                proc.stdin.write(frame.tobytes())
            proc.stdin.close()
            stderr_bytes = proc.stderr.read() if proc.stderr else b""
            rc = proc.wait(timeout=30)
            if rc != 0 or not out_path.exists():
                detail = stderr_bytes.decode("utf-8", errors="replace").strip()
                raise RuntimeError(f"FFmpeg review clip encoding failed (rc={rc}): {detail}")
        except Exception:
            proc.kill()
            proc.wait()
            if out_path.exists():
                out_path.unlink(missing_ok=True)
            raise

        return str(out_path)
