"""Taiwan license plate format rules and normalization (pure domain logic)."""

from __future__ import annotations

import re

# Standard Taiwan passenger/commercial formats (normalized without hyphen)
_TW_PATTERNS: tuple[tuple[re.Pattern[str], int], ...] = (
    (re.compile(r"^[A-HJ-NP-Z]{3}[0-9]{4}$"), 3),
    (re.compile(r"^[A-HJ-NP-Z]{2}[0-9]{4}$"), 2),
    (re.compile(r"^[0-9]{4}[A-HJ-NP-Z]{2}$"), 4),
    (re.compile(r"^[A-HJ-NP-Z]{3}[0-9]{3}$"), 3),
    (re.compile(r"^[0-9]{3}[A-HJ-NP-Z]{3}$"), 3),
)

_AMBIGUOUS_CHAR_MAP = str.maketrans({"I": "1", "O": "0", "Q": "0"})


def format_plate_display(compact: str) -> str:
    """Insert hyphen for recognized Taiwan plate formats; otherwise return compact text."""
    for pattern, split_idx in _TW_PATTERNS:
        if pattern.match(compact):
            return f"{compact[:split_idx]}-{compact[split_idx:]}"
    if len(compact) == 7 and compact[:3].isalpha() and compact[3:].isdigit():
        return f"{compact[:3]}-{compact[3:]}"
    return compact


def normalize_plate(raw_text: str) -> tuple[str, bool]:
    """Clean OCR text, correct I/O/Q ambiguity on Taiwan formats, and report format match."""
    compact = re.sub(r"[^A-Z0-9]", "", raw_text.upper())
    if len(compact) < 4 or len(compact) > 8:
        return (compact, False)

    for pattern, _ in _TW_PATTERNS:
        if pattern.match(compact):
            return (format_plate_display(compact), True)

    fixed = compact.translate(_AMBIGUOUS_CHAR_MAP)
    for pattern, _ in _TW_PATTERNS:
        if pattern.match(fixed):
            return (format_plate_display(fixed), True)

    return (format_plate_display(compact), False)
