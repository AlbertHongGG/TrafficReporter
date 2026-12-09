"""Persistent NDJSON worker over dedicated protocol_out stream."""

from __future__ import annotations

import json
import queue
import sys
import threading
from typing import Any, TextIO

from ..application.context import CancelledError, ExecutionContext
from ..application.service import LprService
from .schema import (
    parse_box,
    parse_profile,
    parse_vehicle_category,
    serialize_ai_review_clip,
    serialize_analysis_result,
    serialize_runtime_status,
    serialize_target,
)


class StdioServer:
    """Routes NDJSON requests to LprService with cooperative per-request cancellation."""

    def __init__(self, service: LprService, protocol_out: TextIO, protocol_in: TextIO | None = None) -> None:
        self._service = service
        self._out = protocol_out
        self._in = protocol_in or sys.stdin
        self._write_lock = threading.Lock()
        self._task_queue: queue.Queue[dict[str, Any] | None] = queue.Queue()
        self._cancel_lock = threading.Lock()
        self._cancel_tokens: dict[str, threading.Event] = {}

    def _emit(self, payload: dict[str, Any]) -> None:
        line = json.dumps(payload, ensure_ascii=False)
        with self._write_lock:
            self._out.write(line + "\n")
            self._out.flush()

    def _stdin_reader(self) -> None:
        for raw_line in self._in:
            text = raw_line.strip()
            if not text:
                continue
            try:
                msg = json.loads(text)
            except json.JSONDecodeError:
                continue
            if not isinstance(msg, dict):
                continue

            msg_type = msg.get("type")
            if msg_type == "shutdown":
                self._task_queue.put(None)
                return
            if msg_type == "cancel":
                req_id = str(msg.get("id") or "")
                with self._cancel_lock:
                    token = self._cancel_tokens.get(req_id)
                if token is not None:
                    token.set()
                continue
            if msg_type == "request":
                req_id = str(msg.get("id") or "")
                with self._cancel_lock:
                    self._cancel_tokens[req_id] = threading.Event()
                self._task_queue.put(msg)

        self._task_queue.put(None)

    def serve_forever(self) -> int:
        reader = threading.Thread(target=self._stdin_reader, name="lpr-stdin-reader", daemon=True)
        reader.start()

        while True:
            req = self._task_queue.get()
            if req is None:
                break
            self._handle_request(req)

        return 0

    def _handle_request(self, req: dict[str, Any]) -> None:
        req_id = str(req.get("id") or "")
        action = str(req.get("action") or "")
        payload = req.get("payload") if isinstance(req.get("payload"), dict) else {}

        with self._cancel_lock:
            cancel_event = self._cancel_tokens.setdefault(req_id, threading.Event())

        ctx = ExecutionContext(
            cancel_event=cancel_event,
            on_progress=lambda stage, pct, message: self._emit(
                {
                    "type": "progress",
                    "id": req_id,
                    "stage": stage,
                    "progress": pct,
                    "message": message,
                }
            ),
        )

        try:
            data = self._dispatch(action, payload, ctx)
            self._emit({"type": "result", "id": req_id, "ok": True, "data": data})
        except CancelledError:
            self._emit(
                {
                    "type": "result",
                    "id": req_id,
                    "ok": False,
                    "error": {"code": "CANCELLED", "message": "Cancelled by user"},
                }
            )
        except Exception as exc:
            self._emit(
                {
                    "type": "result",
                    "id": req_id,
                    "ok": False,
                    "error": {"code": "RUNTIME_ERROR", "message": str(exc)},
                }
            )
        finally:
            with self._cancel_lock:
                self._cancel_tokens.pop(req_id, None)

    def _dispatch(self, action: str, payload: dict[str, Any], ctx: ExecutionContext) -> object:
        if action == "status":
            return serialize_runtime_status(self._service.get_status())
        if action == "scan_targets":
            targets = self._service.scan_targets(
                video_path=str(payload["videoPath"]),
                timestamp_ms=int(payload.get("timestampMs", 0)),
                ctx=ctx,
            )
            return {"targets": [serialize_target(t) for t in targets]}
        if action == "analyze_frame":
            res = self._service.analyze_frame(
                video_path=str(payload["videoPath"]),
                timestamp_ms=int(payload.get("timestampMs", 0)),
                roi_box=parse_box(payload.get("roiBox")),
                profile=parse_profile(payload.get("profile")),
                vehicle_category=parse_vehicle_category(payload.get("vehicleCategory")),
                ctx=ctx,
            )
            return serialize_analysis_result(res)
        if action == "analyze_interval":
            raw_anchor_ts = payload.get("anchorTimestampMs")
            anchor_ts = int(raw_anchor_ts) if raw_anchor_ts is not None else None
            res = self._service.analyze_interval(
                video_path=str(payload["videoPath"]),
                start_ms=int(payload.get("startMs", 0)),
                end_ms=int(payload.get("endMs", 0)),
                anchor_box=parse_box(payload.get("anchorBox")),
                anchor_timestamp_ms=anchor_ts,
                profile=parse_profile(payload.get("profile")),
                vehicle_category=parse_vehicle_category(payload.get("vehicleCategory")),
                ctx=ctx,
            )
            return serialize_analysis_result(res)
        if action == "prepare_ai_clip":
            anchor_box = parse_box(payload.get("anchorBox"))
            if anchor_box is None:
                raise ValueError("prepare_ai_clip requires anchorBox")
            clip = self._service.prepare_ai_clip(
                video_path=str(payload["videoPath"]),
                anchor_box=anchor_box,
                anchor_timestamp_ms=int(payload.get("anchorTimestampMs", 0)),
                ffmpeg_path=str(payload["ffmpegPath"]) if payload.get("ffmpegPath") else None,
                step_ms=int(payload.get("stepMs", 500)),
                ctx=ctx,
            )
            return serialize_ai_review_clip(clip)
        raise ValueError(f"Unsupported action: {action}")
