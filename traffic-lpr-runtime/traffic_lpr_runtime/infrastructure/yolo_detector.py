"""Lazy-loaded YOLO26s vehicle detector and lightweight anchor tracker."""

from __future__ import annotations

from pathlib import Path
from typing import Any

import numpy as np

from ..domain.models import Box, Target
from .runtime_env import default_yolo_model_path

VEHICLE_CLASS_LABELS: dict[int, str] = {
    2: "Car",
    3: "Motorcycle",
    5: "Bus",
    7: "Truck",
}


class YoloVehicleDetector:
    """Detects vehicles using YOLO26s with lazy model initialization."""

    def __init__(self, model_path: Path | None = None) -> None:
        self._model_path = model_path or default_yolo_model_path()
        self._model: Any = None

    def _ensure_loaded(self) -> Any:
        if self._model is None:
            if not self._model_path.exists():
                raise FileNotFoundError(f"YOLO model not found: {self._model_path}")
            from ultralytics import YOLO  # type: ignore[import-untyped]

            self._model = YOLO(str(self._model_path))
        return self._model

    def detect(self, frame: object, timestamp_ms: int, conf_threshold: float = 0.28) -> list[Target]:
        arr = frame if isinstance(frame, np.ndarray) else None
        if arr is None or arr.size == 0:
            return []
        h, w = arr.shape[:2]
        if h <= 0 or w <= 0:
            return []

        model = self._ensure_loaded()
        results = model.predict(
            source=arr,
            conf=conf_threshold,
            classes=list(VEHICLE_CLASS_LABELS.keys()),
            verbose=False,
        )
        if not results:
            return []

        boxes = results[0].boxes
        if boxes is None:
            return []

        raw_xyxy = boxes.xyxy.cpu().numpy()
        raw_conf = boxes.conf.cpu().numpy()
        raw_cls = boxes.cls.cpu().numpy()

        ranked: list[tuple[float, Box, str, int]] = []
        for xyxy, conf, cls_id in zip(raw_xyxy, raw_conf, raw_cls):
            x1, y1, x2, y2 = [float(v) for v in xyxy]
            norm_box = Box(
                x=x1 / float(w),
                y=y1 / float(h),
                width=max(0.0, (x2 - x1) / float(w)),
                height=max(0.0, (y2 - y1) / float(h)),
            ).clamped()
            if norm_box.area < 0.002:
                continue
            label = VEHICLE_CLASS_LABELS.get(int(cls_id), "Vehicle")
            conf_pct = int(round(max(0.0, min(1.0, float(conf))) * 100.0))
            score = float(conf) * (0.4 + min(0.6, norm_box.area * 8.0))
            ranked.append((score, norm_box, label, conf_pct))

        ranked.sort(key=lambda item: item[0], reverse=True)
        return [
            Target(
                id=f"target-{idx}",
                label=f"#{idx} {label}",
                confidence=conf_pct,
                timestamp_ms=timestamp_ms,
                box=norm_box,
            )
            for idx, (_, norm_box, label, conf_pct) in enumerate(ranked[:12], start=1)
        ]

    def track_step(self, frame: object, timestamp_ms: int, anchor: Box) -> Box | None:
        candidates = self.detect(frame, timestamp_ms, conf_threshold=0.24)
        if not candidates:
            return None

        ax, ay = anchor.center
        best_score = -1.0
        best_box: Box | None = None

        for cand in candidates:
            iou = anchor.iou(cand.box)
            cx, cy = cand.box.center
            dist = ((cx - ax) ** 2 + (cy - ay) ** 2) ** 0.5
            if iou < 0.08 and dist > 0.22:
                continue
            score = iou * 2.0 + max(0.0, 1.0 - dist * 3.0) * 0.5
            if score > best_score:
                best_score = score
                best_box = cand.box

        return best_box
