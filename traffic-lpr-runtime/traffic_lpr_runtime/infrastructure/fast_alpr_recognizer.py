"""Lazy-loaded FastALPR recognizer running pure in-memory numpy inference."""

from __future__ import annotations

from typing import Any, Sequence

import cv2
import numpy as np

from ..domain.models import Box, PlateObservation
from .video_source import box_to_pixels, compute_sharpness


def _enhance_plate_crop(crop: np.ndarray) -> np.ndarray:
    if crop.size == 0:
        return crop
    lab = cv2.cvtColor(crop, cv2.COLOR_BGR2LAB)
    l_ch, a_ch, b_ch = cv2.split(lab)
    l_eq = cv2.createCLAHE(clipLimit=2.0, tileGridSize=(4, 4)).apply(l_ch)
    contrast = cv2.cvtColor(cv2.merge([l_eq, a_ch, b_ch]), cv2.COLOR_LAB2BGR)
    blurred = cv2.GaussianBlur(contrast, (0, 0), sigmaX=1.2)
    return cv2.addWeighted(contrast, 1.45, blurred, -0.45, 0)


class FastAlprRecognizer:
    """In-memory FastALPR wrapper (yolo-v9 detector + cct-s-v2-global-model OCR)."""

    def __init__(
        self,
        detector_model: str = "yolo-v9-t-384-license-plate-end2end",
        ocr_model: str = "cct-s-v2-global-model",
        providers: Sequence[str] | None = None,
    ) -> None:
        self._detector_model = detector_model
        self._ocr_model = ocr_model
        self._providers = list(providers) if providers is not None else ["CPUExecutionProvider"]
        self._alpr: Any = None

    def _ensure_loaded(self) -> Any:
        if self._alpr is None:
            from fast_alpr import ALPR  # type: ignore[import-untyped]

            self._alpr = ALPR(
                detector_model=self._detector_model,
                detector_providers=self._providers,
                ocr_model=self._ocr_model,
                ocr_providers=self._providers,
            )
        return self._alpr

    def recognize(
        self,
        roi_image: object,
        timestamp_ms: int,
        try_enhanced: bool = True,
    ) -> list[PlateObservation]:
        arr = roi_image if isinstance(roi_image, np.ndarray) else None
        if arr is None or arr.size == 0:
            return []
        h, w = arr.shape[:2]
        if h < 12 or w < 24:
            return []

        alpr = self._ensure_loaded()
        observations = self._predict_once(alpr, arr, arr, timestamp_ms)

        best_conf = max((obs.confidence for obs in observations), default=0.0)
        if try_enhanced and best_conf < 0.72:
            enhanced = _enhance_plate_crop(arr)
            observations.extend(self._predict_once(alpr, enhanced, arr, timestamp_ms))

        return observations

    def _predict_once(
        self,
        alpr: Any,
        inference_img: np.ndarray,
        display_img: np.ndarray,
        timestamp_ms: int,
    ) -> list[PlateObservation]:
        h, w = inference_img.shape[:2]
        alpr_results = alpr.predict(inference_img)
        observations: list[PlateObservation] = []

        for item in alpr_results or []:
            ocr = getattr(item, "ocr", None)
            det = getattr(item, "detection", None)
            if ocr is None or not getattr(ocr, "text", None):
                continue

            raw_text = str(ocr.text).strip()
            raw_conf = getattr(ocr, "confidence", 0.0)
            if isinstance(raw_conf, (list, tuple)):
                char_confs = tuple(float(c) for c in raw_conf)
                overall_conf = float(sum(char_confs) / len(char_confs)) if char_confs else 0.0
            else:
                overall_conf = float(raw_conf or 0.0)
                clean_len = len(raw_text.replace("-", "").replace(" ", ""))
                char_confs = tuple([overall_conf] * clean_len)

            bbox = getattr(det, "bounding_box", None)
            if bbox is not None:
                x1 = max(0, int(getattr(bbox, "x1", 0)))
                y1 = max(0, int(getattr(bbox, "y1", 0)))
                x2 = min(w, int(getattr(bbox, "x2", w)))
                y2 = min(h, int(getattr(bbox, "y2", h)))
            else:
                x1, y1, x2, y2 = 0, 0, w, h

            norm_box = Box(
                x=x1 / float(w),
                y=y1 / float(h),
                width=max(0.0, (x2 - x1) / float(w)),
                height=max(0.0, (y2 - y1) / float(h)),
            ).clamped()

            px1, py1, px2, py2 = box_to_pixels(norm_box, w, h, pad_ratio=0.06)
            crop = display_img[py1:py2, px1:px2]
            observations.append(
                PlateObservation(
                    raw_text=raw_text,
                    confidence=max(0.0, min(1.0, overall_conf)),
                    char_confidences=char_confs,
                    sharpness=compute_sharpness(crop),
                    timestamp_ms=timestamp_ms,
                    plate_crop=crop,
                )
            )
        return observations
