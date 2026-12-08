"""Taiwan license plate format rules, vehicle-category priors, and normalization."""

from __future__ import annotations

import re

from .models import VehicleCategory

# (compiled regex, hyphen split index, kind: "auto7" | "auto6" | "moto6")
_TW_PATTERNS: tuple[tuple[re.Pattern[str], int, str], ...] = (
    # New 7-char (passenger/electric/rental/motorcycle): 3 letters + 4 digits
    (re.compile(r"^[A-HJ-NP-Z]{3}[0-9]{4}$"), 3, "auto7"),
    # 6-char passenger: 2 letters + 4 digits or 4 digits + 2 letters
    (re.compile(r"^[A-HJ-NP-Z]{2}[0-9]{4}$"), 2, "auto6"),
    (re.compile(r"^[0-9]{4}[A-HJ-NP-Z]{2}$"), 4, "auto6"),
    # 6-char motorcycle / old heavy: 3 letters + 3 digits or 3 digits + 3 letters
    (re.compile(r"^[A-HJ-NP-Z]{3}[0-9]{3}$"), 3, "moto6"),
    (re.compile(r"^[0-9]{3}[A-HJ-NP-Z]{3}$"), 3, "moto6"),
)

_AMBIGUOUS_CHAR_MAP = str.maketrans({"I": "1", "O": "0", "Q": "0"})


def format_plate_display(compact: str) -> str:
    """Insert hyphen for recognized Taiwan plate formats; otherwise return compact text."""
    for pattern, split_idx, _ in _TW_PATTERNS:
        if pattern.match(compact):
            return f"{compact[:split_idx]}-{compact[split_idx:]}"
    if len(compact) == 7 and compact[:3].isalpha() and compact[3:].isdigit():
        return f"{compact[:3]}-{compact[3:]}"
    return compact


def _pattern_boost(kind: str, vehicle_category: VehicleCategory) -> float:
    if vehicle_category in ("car", "commercial"):
        if kind == "auto7":
            return 1.28
        if kind == "auto6":
            return 1.15
        # For 4-wheel cars, 3-letter+3-digit is often a truncated 7-char plate (e.g. BMY-959 vs BMY-9591)
        return 0.86
    if vehicle_category == "motorcycle":
        if kind in ("auto7", "moto6"):
            return 1.25
        return 0.95
    return 1.2


def normalize_plate(
    raw_text: str,
    vehicle_category: VehicleCategory = "unknown",
) -> tuple[str, bool, float]:
    """Clean OCR text, apply I/O/Q fixes on Taiwan formats, and return (display, is_tw, weight_boost)."""
    compact = re.sub(r"[^A-Z0-9]", "", raw_text.upper())
    if len(compact) < 4 or len(compact) > 8:
        return (compact, False, 0.85)

    for pattern, _, kind in _TW_PATTERNS:
        if pattern.match(compact):
            return (format_plate_display(compact), True, _pattern_boost(kind, vehicle_category))

    fixed = compact.translate(_AMBIGUOUS_CHAR_MAP)
    for pattern, _, kind in _TW_PATTERNS:
        if pattern.match(fixed):
            return (format_plate_display(fixed), True, _pattern_boost(kind, vehicle_category))

    return (format_plate_display(compact), False, 0.88)
