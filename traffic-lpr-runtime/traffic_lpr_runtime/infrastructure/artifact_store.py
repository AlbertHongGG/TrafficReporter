"""Disk thumbnail writer for target crops and plate evidence images."""

from __future__ import annotations

import hashlib
from pathlib import Path

import cv2
import numpy as np

from ..domain.models import Box
from .runtime_env import default_cache_dir
from .video_source import box_to_pixels


class DiskArtifactStore:
    def __init__(self, cache_dir: Path | None = None) -> None:
        self._cache_dir = cache_dir or default_cache_dir()

    def save_target_thumbnail(self, frame: object, box: Box, key: str) -> str | None:
        arr = frame if isinstance(frame, np.ndarray) else None
        if arr is None or arr.size == 0:
            return None
        h, w = arr.shape[:2]
        x1, y1, x2, y2 = box_to_pixels(box, w, h, pad_ratio=0.05)
        crop = arr[y1:y2, x1:x2]
        return self._write_jpeg(crop, "target", key, max_width=260)

    def save_plate_evidence(self, plate_crop: object, key: str) -> str | None:
        arr = plate_crop if isinstance(plate_crop, np.ndarray) else None
        if arr is None or arr.size == 0:
            return None
        return self._write_jpeg(arr, "plate", key, max_width=320)

    def _write_jpeg(self, image: np.ndarray, prefix: str, key: str, max_width: int) -> str | None:
        if image.size == 0:
            return None
        self._cache_dir.mkdir(parents=True, exist_ok=True)
        digest = hashlib.sha1(key.encode("utf-8")).hexdigest()[:12]
        out_path = self._cache_dir / f"{prefix}_{digest}.jpg"

        h, w = image.shape[:2]
        resized = image
        if w > max_width > 0:
            scale = max_width / float(w)
            resized = cv2.resize(
                image,
                (max_width, max(1, int(h * scale))),
                interpolation=cv2.INTER_AREA,
            )

        ok = cv2.imwrite(str(out_path), resized, [int(cv2.IMWRITE_JPEG_QUALITY), 92])
        return str(out_path) if ok else None
