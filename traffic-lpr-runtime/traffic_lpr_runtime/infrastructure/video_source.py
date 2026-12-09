"""OpenCV video decoding and Laplacian sharpness scoring."""

from __future__ import annotations

from pathlib import Path

import cv2
import numpy as np

from ..domain.models import Box


def box_to_pixels(box: Box, frame_w: int, frame_h: int, pad_ratio: float = 0.0) -> tuple[int, int, int, int]:
    px_pad = box.width * pad_ratio
    py_pad = box.height * pad_ratio
    x1 = max(0, int((box.x - px_pad) * frame_w))
    y1 = max(0, int((box.y - py_pad) * frame_h))
    x2 = min(frame_w, int((box.x + box.width + px_pad) * frame_w))
    y2 = min(frame_h, int((box.y + box.height + py_pad) * frame_h))
    return (x1, y1, max(x1 + 1, x2), max(y1 + 1, y2))


def compute_sharpness(crop: np.ndarray) -> float:
    """Normalized Laplacian variance on a fixed-width grayscale patch."""
    if crop.size == 0:
        return 0.0
    h, w = crop.shape[:2]
    if h < 8 or w < 12:
        return 0.0

    gray = cv2.cvtColor(crop, cv2.COLOR_BGR2GRAY) if crop.ndim == 3 else crop
    target_w = 160
    target_h = max(16, int(round(h * (target_w / float(w)))))
    normalized = cv2.resize(gray, (target_w, target_h), interpolation=cv2.INTER_AREA)
    return float(cv2.Laplacian(normalized, cv2.CV_64F).var())


class OpenCvFrameSession:
    """Scoped VideoCapture wrapper reused across all frame reads in one request."""

    def __init__(self, path: str | Path) -> None:
        self._path = Path(path)
        self._cap: cv2.VideoCapture | None = None
        self.fps = 30.0
        self.duration_ms = 0

    def __enter__(self) -> "OpenCvFrameSession":
        cap = cv2.VideoCapture(str(self._path))
        if not cap.isOpened():
            raise FileNotFoundError(f"Unable to open video: {self._path}")
        self._cap = cap
        raw_fps = float(cap.get(cv2.CAP_PROP_FPS) or 0.0)
        self.fps = raw_fps if 1.0 <= raw_fps <= 240.0 else 30.0
        self.frame_count = int(cap.get(cv2.CAP_PROP_FRAME_COUNT) or 0)
        self.duration_ms = int((self.frame_count / self.fps) * 1000.0) if self.frame_count > 0 else 0
        return self

    def __exit__(self, *_args: object) -> None:
        if self._cap is not None:
            self._cap.release()
            self._cap = None

    def read_frame(self, timestamp_ms: int) -> np.ndarray:
        if self._cap is None:
            raise RuntimeError("OpenCvFrameSession must be entered via with-statement")
        clamped_ms = max(0, timestamp_ms)
        if self.duration_ms > 0:
            clamped_ms = min(clamped_ms, max(0, self.duration_ms - 1))

        # Try exact seek, then slightly backed-off seek & last valid frame index for VFR MP4 tails
        self._cap.set(cv2.CAP_PROP_POS_MSEC, float(clamped_ms))
        ok, frame = self._cap.read()
        if (not ok or frame is None) and clamped_ms > 80:
            self._cap.set(cv2.CAP_PROP_POS_MSEC, float(max(0, clamped_ms - 80)))
            ok, frame = self._cap.read()
        if (not ok or frame is None) and self.frame_count > 1:
            self._cap.set(cv2.CAP_PROP_POS_FRAMES, float(max(0, self.frame_count - 2)))
            ok, frame = self._cap.read()
        if not ok or frame is None:
            raise RuntimeError(f"Failed to decode frame at {clamped_ms} ms")
        return frame

    def sample_timestamps(self, start_ms: int, end_ms: int, count: int) -> list[int]:
        lo = max(0, start_ms)
        hi = max(lo + 1, end_ms)
        if self.duration_ms > 0:
            hi = min(hi, self.duration_ms)
            lo = min(lo, max(0, hi - 1))
        n = max(1, count)
        if n == 1 or hi <= lo + 1:
            return [lo]
        step = (hi - lo) / float(n - 1)
        return [int(round(lo + i * step)) for i in range(n)]

    def crop_and_score(self, frame: object, box: Box, pad_ratio: float = 0.0) -> tuple[np.ndarray, float]:
        arr = frame  # type: ignore[assignment]
        h, w = arr.shape[:2]  # type: ignore[attr-defined]
        x1, y1, x2, y2 = box_to_pixels(box, w, h, pad_ratio=pad_ratio)
        patch = arr[y1:y2, x1:x2]  # type: ignore[index]
        return (patch, compute_sharpness(patch))


class OpenCvFrameSourceFactory:
    def open(self, video_path: str) -> OpenCvFrameSession:
        return OpenCvFrameSession(video_path)
