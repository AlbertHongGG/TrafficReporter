"""Execution profile parameters for LPR sampling and enhancement."""

from __future__ import annotations

from dataclasses import dataclass

from ..domain.models import AnalysisProfile


@dataclass(frozen=True, slots=True)
class ProfileSettings:
    sample_frames: int
    top_k_frames: int
    try_enhanced: bool


PROFILE_CONFIGS: dict[AnalysisProfile, ProfileSettings] = {
    "fast": ProfileSettings(sample_frames=8, top_k_frames=4, try_enhanced=False),
    "balanced": ProfileSettings(sample_frames=16, top_k_frames=8, try_enhanced=True),
    "precision": ProfileSettings(sample_frames=28, top_k_frames=12, try_enhanced=True),
}


def resolve_profile_settings(profile: AnalysisProfile) -> ProfileSettings:
    return PROFILE_CONFIGS.get(profile, PROFILE_CONFIGS["balanced"])
