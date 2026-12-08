"""Execution context encapsulating cooperative cancellation and progress reporting."""

from __future__ import annotations

import threading
from dataclasses import dataclass, field
from typing import Callable

ProgressReporter = Callable[[str, int, str], None]


class CancelledError(RuntimeError):
    """Raised when an operation is cancelled via its ExecutionContext."""


@dataclass(slots=True)
class ExecutionContext:
    cancel_event: threading.Event = field(default_factory=threading.Event)
    on_progress: ProgressReporter | None = None

    def check_cancelled(self) -> None:
        if self.cancel_event.is_set():
            raise CancelledError("Task cancelled by caller")

    def report(self, stage: str, progress: int, message: str) -> None:
        if self.on_progress is not None:
            self.on_progress(stage, max(0, min(100, int(progress))), message)
