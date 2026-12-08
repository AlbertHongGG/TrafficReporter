"""Transport layer NDJSON protocol and stdout isolation tests."""

from __future__ import annotations

import json
import subprocess
import sys
from pathlib import Path


def test_ndjson_server_status_and_shutdown_from_standalone_venv() -> None:
    runtime_root = Path(__file__).resolve().parents[1]
    proc = subprocess.Popen(
        [sys.executable, "-m", "traffic_lpr_runtime", "serve"],
        cwd=str(runtime_root),
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        text=True,
    )
    assert proc.stdin is not None and proc.stdout is not None
    proc.stdin.write(json.dumps({"type": "request", "id": "r1", "action": "status", "payload": {}}) + "\n")
    proc.stdin.write(json.dumps({"type": "shutdown"}) + "\n")
    proc.stdin.flush()

    line = proc.stdout.readline().strip()
    proc.wait(timeout=10)
    assert proc.returncode == 0
    msg = json.loads(line)
    assert msg["type"] == "result"
    assert msg["id"] == "r1"
    assert msg["ok"] is True
    assert msg["data"]["yoloModelPresent"] is True
