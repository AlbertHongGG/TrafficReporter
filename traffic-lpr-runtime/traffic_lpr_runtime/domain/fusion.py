"""Multi-frame weighted character-position voting for license plate consensus."""

from __future__ import annotations

from collections import defaultdict
from typing import Sequence

from .models import Candidate, PlateObservation
from .plate_rules import normalize_plate


def fuse_observations(observations: Sequence[PlateObservation]) -> list[Candidate]:
    """Fuse Top-K sharp plate readings into ranked candidates using positional voting."""
    if not observations:
        return []

    max_sharp = max((obs.sharpness for obs in observations), default=1.0) or 1.0

    by_length: dict[int, list[tuple[str, float, tuple[float, ...]]]] = defaultdict(list)
    direct_scores: dict[str, float] = defaultdict(float)
    direct_counts: dict[str, int] = defaultdict(int)
    direct_best_conf: dict[str, float] = defaultdict(float)

    for obs in observations:
        formatted, is_tw = normalize_plate(obs.raw_text)
        compact = formatted.replace("-", "")
        if len(compact) < 4:
            continue

        sharp_factor = 0.65 + 0.35 * min(1.0, obs.sharpness / max_sharp)
        format_boost = 1.2 if is_tw else 0.9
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

        consensus_fmt, is_tw = normalize_plate("".join(voted_chars))
        avg_pos_conf = pos_conf_sum / float(length)
        consensus_score = sum(w for _, w, _ in items) * avg_pos_conf * (1.15 if is_tw else 0.95)
        if consensus_score > direct_scores.get(consensus_fmt, 0.0):
            direct_scores[consensus_fmt] = consensus_score
            direct_counts[consensus_fmt] = max(direct_counts[consensus_fmt], len(items))
            direct_best_conf[consensus_fmt] = max(direct_best_conf[consensus_fmt], min(0.99, avg_pos_conf))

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
