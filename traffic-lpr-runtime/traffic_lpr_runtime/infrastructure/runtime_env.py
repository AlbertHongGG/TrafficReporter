"""Windows DLL priming, permanent stdout isolation, and runtime device probing."""

from __future__ import annotations

import os
import sys
from pathlib import Path
from typing import TextIO

from ..domain.models import RuntimeStatus


def package_root() -> Path:
    return Path(__file__).resolve().parent.parent.parent


def default_yolo_model_path() -> Path:
    env_override = os.environ.get("TRAFFIC_LPR_YOLO_MODEL")
    if env_override:
        return Path(env_override)
    return package_root() / "models" / "yolo26s.pt"


def default_cache_dir() -> Path:
    env_dir = os.environ.get("TRAFFIC_LPR_CACHE_DIR")
    if env_dir:
        path = Path(env_dir)
    else:
        import tempfile

        path = Path(tempfile.gettempdir()) / "traffic_reporter_lpr_cache"
    path.mkdir(parents=True, exist_ok=True)
    return path


def prime_environment() -> None:
    """Suppress library telemetry and register CUDA/cuDNN DLL paths on Windows."""
    os.environ.setdefault("YOLO_VERBOSE", "False")
    os.environ.setdefault("ULTRALYTICS_AUTOINSTALL", "False")
    os.environ.setdefault("OMP_NUM_THREADS", "2")

    if sys.platform != "win32":
        return

    site_packages = Path(sys.prefix) / "Lib" / "site-packages"
    for pkg in ("nvidia", "torch"):
        base = site_packages / pkg
        if not base.exists():
            continue
        for bin_dir in base.rglob("*"):
            if bin_dir.is_dir() and bin_dir.name in ("bin", "lib"):
                try:
                    os.add_dll_directory(str(bin_dir))
                except OSError:
                    pass
                path_str = str(bin_dir)
                if path_str not in os.environ.get("PATH", ""):
                    os.environ["PATH"] = f"{path_str};{os.environ.get('PATH', '')}"


def claim_protocol_stdout() -> TextIO:
    """Physically duplicate fd=1 for NDJSON framing and redirect both C fd=1 and sys.stdout to stderr."""
    try:
        sys.stdout.flush()
    except Exception:
        pass
    try:
        saved_fd = os.dup(1)
        os.dup2(2, 1)
        sys.stdout = sys.stderr
        return os.fdopen(saved_fd, "w", encoding="utf-8", buffering=1)
    except OSError:
        protocol_out = sys.stdout
        sys.stdout = sys.stderr
        return protocol_out


def resolve_onnx_providers() -> list[str]:
    """Select active ONNX execution providers while excluding missing TensorRT."""
    providers: list[str] = []
    try:
        import onnxruntime as ort  # type: ignore[import-untyped]

        available = set(ort.get_available_providers())
        if "CUDAExecutionProvider" in available:
            providers.append("CUDAExecutionProvider")
        elif "DmlExecutionProvider" in available:
            providers.append("DmlExecutionProvider")
    except Exception:
        pass

    providers.append("CPUExecutionProvider")
    return providers


class SystemEnvironmentProbe:
    """Lightweight readiness probe that never eagerly loads ML weights."""

    def __init__(self, model_path: Path | None = None) -> None:
        self._model_path = model_path or default_yolo_model_path()

    def check_status(self) -> RuntimeStatus:
        device = "cpu"
        gpu_available = False

        try:
            import onnxruntime as ort  # type: ignore[import-untyped]

            providers = ort.get_available_providers()
            if "CUDAExecutionProvider" in providers:
                device = "cuda"
                gpu_available = True
            elif "DmlExecutionProvider" in providers:
                device = "directml"
                gpu_available = True
        except Exception:
            pass

        if not gpu_available:
            try:
                import torch  # type: ignore[import-untyped]

                if torch.cuda.is_available():
                    device = "cuda"
                    gpu_available = True
            except Exception:
                pass

        present = self._model_path.exists()
        return RuntimeStatus(
            ready=present,
            device=device,
            gpu_available=gpu_available,
            yolo_model_present=present,
            python_version=f"{sys.version_info.major}.{sys.version_info.minor}.{sys.version_info.micro}",
            message="Ready" if present else f"Missing model: {self._model_path.name}",
        )
