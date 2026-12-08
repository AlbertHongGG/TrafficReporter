"""Multi-frame weighted character-position voting with prefix/suffix truncation subsumption."""

from __future__ import annotations

from collections import defaultdict
from typing import Sequence

from .models import Candidate, PlateObservation, VehicleCategory
from .plate_rules import normalize_plate


def _absorb_truncated_variants(
    direct_scores: dict[str, float],
    direct_counts: dict[str, int],
    direct_best_conf: dict[str, float],
) -> None:
    """Merge 1-char truncated prefix/suffix reads (e.g. BMY-959) into full reads (BMY-9591)."""
    plates = list(direct_scores.keys())
    for short_plate in plates:
        short_compact = short_plate.replace("-", "")
        if len(short_compact) < 5:
            continue
        # Find longer plates that contain short_compact as a direct 1-char prefix or suffix
        matches: list[str] = []
        for full_plate in plates:
            if full_plate == short_plate:
                continue
            full_compact = full_plate.replace("-", "")
            if len(full_compact) - len(short_compact) == 1 and (
                full_compact.startswith(short_compact) or full_compact.endswith(short_compact)
            ):
                matches.append(full_plate)

        if not matches:
            continue

        # Pick the strongest longer candidate as parent if it has solid OCR confidence
        best_full = max(matches, key=lambda p: (direct_scores[p], direct_best_conf[p]))
        if direct_best_conf[best_full] < 0.65:
            continue

        short_score = direct_scores[short_plate]
        direct_scores[best_full] += short_score * 0.65
        direct_counts[best_full] += direct_counts[short_plate]
        # Down-rank truncated variant so it cannot outscore the full reading on average confidence
        direct_scores[short_plate] = short_score * 0.35


def fuse_observations(
    observations: Sequence[PlateObservation],
    vehicle_category: VehicleCategory = "unknown",
) -> list[Candidate]:
    """Fuse Top-K sharp plate readings into ranked candidates using positional voting."""
    if not observations:
        return []

    max_sharp = max((obs.sharpness for obs in observations), default=1.0) or 1.0

    by_length: dict[int, list[tuple[str, float, tuple[float, ...]]]] = defaultdict(list)
    direct_scores: dict[str, float] = defaultdict(float)
    direct_counts: dict[str, int] = defaultdict(int)
    direct_best_conf: dict[str, float] = defaultdict(float)

    for obs in observations:
        formatted, _, format_boost = normalize_plate(obs.raw_text, vehicle_category)
        compact = formatted.replace("-", "")
        if len(compact) < 4:
            continue

        sharp_factor = 0.65 + 0.35 * min(1.0, obs.sharpness / max_sharp)
        weight = max(0.05, obs.confidence) * sharp_factor * format_boost

        char_confs = obs.char_confidences
        if len(char_confs) != len(compact):
            char_confs = tuple([obs.confidence] * len(compact))

        by_length[len(compact)].append((compact, weight, char_confs))
        direct_scores[formatted] += weight
        direct_counts[formatted] += 1
        direct_best_conf[formatted] = max(direct_best_conf[formatted], obs.confidence)

    if not direct_scores:
        return []

    for length, items in by_length.items():
        if len(items) < 2:
            continue
        voted_chars: list[str] = []
        pos_conf_sum = 0.0
        for pos in range(length):
            char_votes: dict[str, float] = defaultdict(float)
            for compact, weight, char_confs in items:
                char_votes[compact[pos]] += weight * max(0.1, char_confs[pos])
            best_char = max(char_votes.items(), key=lambda kv: kv[1])[0]
            pos_conf_sum += char_votes[best_char] / (sum(char_votes.values()) or 1.0)
            voted_chars.append(best_char)

        consensus_fmt, _, format_boost = normalize_plate("".join(voted_chars), vehicle_category)
        avg_pos_conf = pos_conf_sum / float(length)
        consensus_score = sum(w for _, w, _ in items) * avg_pos_conf * format_boost
        if consensus_score > direct_scores.get(consensus_fmt, 0.0):
            direct_scores[consensus_fmt] = consensus_score
            direct_counts[consensus_fmt] = max(direct_counts[consensus_fmt], len(items))
            direct_best_conf[consensus_fmt] = max(direct_best_conf[consensus_fmt], min(0.99, avg_pos_conf))

    _absorb_truncated_variants(direct_scores, direct_counts, direct_best_conf)

    total_score = sum(direct_scores.values()) or 1.0
    ranked = sorted(
        direct_scores.items(),
        key=lambda kv: (kv[1], direct_counts[kv[0]], direct_best_conf[kv[0]]),
        reverse=True,
    )

    candidates: list[Candidate] = []
    for plate, score in ranked[:6]:
        vote_share = min(1.0, score / total_score)
        peak_conf = direct_best_conf[plate]
        blended_pct = int(round(max(1.0, min(99.0, (peak_conf * 0.65 + vote_share * 0.35) * 100.0))))
        candidates.append(
            Candidate(
                plate=plate,
                confidence=blended_pct,
                support_count=direct_counts[plate],
            )
        )
    return candidates
