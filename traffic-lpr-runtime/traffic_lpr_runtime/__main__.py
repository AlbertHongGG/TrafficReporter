"""Composition Root for traffic-lpr-runtime."""

from __future__ import annotations

import argparse
import json
import sys

from .application.service import LprService
from .infrastructure.anchor_tracker import AnchorTargetTracker
from .infrastructure.artifact_store import DiskArtifactStore
from .infrastructure.fast_alpr_recognizer import FastAlprRecognizer
from .infrastructure.review_clip import FfmpegReviewClipWriter
from .infrastructure.runtime_env import (
    SystemEnvironmentProbe,
    claim_protocol_stdout,
    prime_environment,
    resolve_onnx_providers,
)
from .infrastructure.video_source import OpenCvFrameSourceFactory
from .infrastructure.yolo_detector import YoloVehicleDetector
from .transport.schema import serialize_runtime_status
from .transport.stdio_server import StdioServer


def build_service() -> LprService:
    detector = YoloVehicleDetector()
    return LprService(
        frames=OpenCvFrameSourceFactory(),
        detector=detector,
        tracker=AnchorTargetTracker(detector),
        recognizer=FastAlprRecognizer(providers=resolve_onnx_providers()),
        artifacts=DiskArtifactStore(),
        env_probe=SystemEnvironmentProbe(),
        review_writer=FfmpegReviewClipWriter(),
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(prog="traffic-lpr-runtime")
    subparsers = parser.add_subparsers(dest="command", required=True)
    subparsers.add_parser("serve", help="Run persistent NDJSON stdio worker")
    subparsers.add_parser("status", help="Inspect runtime readiness without loading ML weights")

    args = parser.parse_args(argv)
    prime_environment()

    if args.command == "status":
        service = build_service()
        print(json.dumps(serialize_runtime_status(service.get_status()), ensure_ascii=False))
        return 0

    if args.command == "serve":
        protocol_out = claim_protocol_stdout()
        service = build_service()
        return StdioServer(service=service, protocol_out=protocol_out).serve_forever()

    return 1


if __name__ == "__main__":
    raise SystemExit(main(sys.argv[1:]))
