use std::collections::{HashMap, VecDeque};
use std::io::{BufRead, BufReader, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::core::error::{AppError, AppResult};
use crate::core::process::apply_no_window;
use crate::domains::lpr::protocol::{
    WorkerControlEnvelope, WorkerOutputMessage, WorkerRequestEnvelope,
};

type RouteMap = Arc<Mutex<HashMap<String, mpsc::Sender<WorkerOutputMessage>>>>;
type StderrTail = Arc<Mutex<VecDeque<String>>>;

const STDERR_TAIL_CAP: usize = 15;

struct WorkerSession {
    child: Child,
    stdin: Arc<Mutex<ChildStdin>>,
    routes: RouteMap,
    stderr_tail: StderrTail,
}

struct RouteGuard {
    req_id: String,
    routes: RouteMap,
}

impl Drop for RouteGuard {
    fn drop(&mut self) {
        if let Ok(mut map) = self.routes.lock() {
            map.remove(&self.req_id);
        }
    }
}

pub struct LprWorkerManager {
    session: Mutex<Option<WorkerSession>>,
    active_request_id: Mutex<Option<String>>,
    next_id: AtomicU64,
}

impl Default for LprWorkerManager {
    fn default() -> Self {
        Self {
            session: Mutex::new(None),
            active_request_id: Mutex::new(None),
            next_id: AtomicU64::new(1),
        }
    }
}

impl LprWorkerManager {
    pub fn execute<F>(&self, action: &str, payload: Value, mut on_progress: F) -> AppResult<Value>
    where
        F: FnMut(String, u32, String),
    {
        let (stdin, routes, stderr_tail) = self.ensure_session()?;
        let req_id = format!("lpr-{}", self.next_id.fetch_add(1, Ordering::SeqCst));

        let (tx, rx) = mpsc::channel::<WorkerOutputMessage>();
        {
            let mut map = routes
                .lock()
                .map_err(|_| AppError::Internal("LPR route table lock poisoned".to_string()))?;
            map.insert(req_id.clone(), tx);
        }
        let _route_guard = RouteGuard {
            req_id: req_id.clone(),
            routes,
        };

        let is_status = action == "status";
        if !is_status {
            if let Ok(mut active) = self.active_request_id.lock() {
                *active = Some(req_id.clone());
            }
        }

        let write_result = Self::write_request(&stdin, &req_id, action, payload);
        if let Err(err) = write_result {
            if !is_status {
                self.clear_active_id(&req_id);
            }
            self.force_kill();
            return Err(err);
        }

        let wait_result = Self::await_response(&rx, &stderr_tail, &mut on_progress);
        if !is_status {
            self.clear_active_id(&req_id);
        }

        if let Err(AppError::Internal(_)) = &wait_result {
            self.force_kill();
        }
        wait_result
    }

    pub fn cancel_active(&self) {
        let req_id = self
            .active_request_id
            .lock()
            .ok()
            .and_then(|g| g.clone());
        let Some(req_id) = req_id else {
            return;
        };

        let stdin_arc = self
            .session
            .lock()
            .ok()
            .and_then(|g| g.as_ref().map(|s| Arc::clone(&s.stdin)));

        if let Some(stdin) = stdin_arc {
            if let Ok(mut writer) = stdin.lock() {
                let msg = WorkerControlEnvelope {
                    msg_type: "cancel",
                    id: Some(&req_id),
                };
                if let Ok(line) = serde_json::to_string(&msg) {
                    let _ = writeln!(writer, "{line}");
                    let _ = writer.flush();
                }
            }
        }
    }

    pub fn shutdown(&self) {
        let taken = self.session.lock().ok().and_then(|mut g| g.take());
        let Some(mut session) = taken else {
            return;
        };

        if let Ok(mut writer) = session.stdin.lock() {
            let msg = WorkerControlEnvelope {
                msg_type: "shutdown",
                id: None,
            };
            if let Ok(line) = serde_json::to_string(&msg) {
                let _ = writeln!(writer, "{line}");
                let _ = writer.flush();
            }
        }

        let deadline = Instant::now() + Duration::from_millis(800);
        while Instant::now() < deadline {
            if let Ok(Some(_)) = session.child.try_wait() {
                return;
            }
            std::thread::sleep(Duration::from_millis(40));
        }
        let _ = session.child.kill();
        let _ = session.child.wait();
    }

    fn clear_active_id(&self, req_id: &str) {
        if let Ok(mut active) = self.active_request_id.lock() {
            if active.as_deref() == Some(req_id) {
                *active = None;
            }
        }
    }

    fn force_kill(&self) {
        if let Ok(mut guard) = self.session.lock() {
            if let Some(mut session) = guard.take() {
                if let Ok(mut map) = session.routes.lock() {
                    map.clear();
                }
                let _ = session.child.kill();
                let _ = session.child.wait();
            }
        }
    }

    fn ensure_session(&self) -> AppResult<(Arc<Mutex<ChildStdin>>, RouteMap, StderrTail)> {
        let mut guard = self
            .session
            .lock()
            .map_err(|_| AppError::Internal("LPR session lock poisoned".to_string()))?;

        if let Some(existing) = guard.as_mut() {
            if let Ok(None) = existing.child.try_wait() {
                return Ok((
                    Arc::clone(&existing.stdin),
                    Arc::clone(&existing.routes),
                    Arc::clone(&existing.stderr_tail),
                ));
            }
            *guard = None;
        }

        let runtime_dir = resolve_runtime_dir()?;
        let python_exe = resolve_python_executable(&runtime_dir);
        let cache_dir = std::env::temp_dir().join("traffic_reporter_lpr_cache");

        let mut cmd = Command::new(&python_exe);
        apply_no_window(&mut cmd);
        cmd.current_dir(&runtime_dir)
            .env("PYTHONPATH", &runtime_dir)
            .env("PYTHONUNBUFFERED", "1")
            .env("PYTHONUTF8", "1")
            .env("PYTHONIOENCODING", "utf-8")
            .env("TRAFFIC_LPR_CACHE_DIR", cache_dir)
            .args(["-m", "traffic_lpr_runtime", "serve"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        let mut child = cmd.spawn().map_err(|err| {
            AppError::Internal(format!(
                "Failed to launch Python LPR worker ({}): {err}",
                python_exe.display()
            ))
        })?;

        let stdin = child
            .stdin
            .take()
            .ok_or_else(|| AppError::Internal("Missing Python worker stdin".to_string()))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| AppError::Internal("Missing Python worker stdout".to_string()))?;
        let stderr = child.stderr.take();

        let stderr_tail: StderrTail = Arc::new(Mutex::new(VecDeque::with_capacity(STDERR_TAIL_CAP)));
        if let Some(err_stream) = stderr {
            let tail_ref = Arc::clone(&stderr_tail);
            std::thread::spawn(move || {
                read_lossy_lines(err_stream, |line| {
                    log::debug!("[lpr-worker] {line}");
                    if let Ok(mut ring) = tail_ref.lock() {
                        if ring.len() >= STDERR_TAIL_CAP {
                            ring.pop_front();
                        }
                        ring.push_back(line);
                    }
                });
            });
        }

        let routes: RouteMap = Arc::new(Mutex::new(HashMap::new()));
        let reader_routes = Arc::clone(&routes);
        std::thread::spawn(move || {
            read_lossy_lines(stdout, |trimmed| {
                let Ok(msg) = serde_json::from_str::<WorkerOutputMessage>(&trimmed) else {
                    log::warn!("[lpr-worker] ignored non-protocol stdout");
                    return;
                };
                let target_id = match &msg {
                    WorkerOutputMessage::Progress { id, .. } => id.as_str(),
                    WorkerOutputMessage::Result { id, .. } => id.as_str(),
                };
                let sender = reader_routes
                    .lock()
                    .ok()
                    .and_then(|map| map.get(target_id).cloned());
                if let Some(tx) = sender {
                    let _ = tx.send(msg);
                }
            });
            if let Ok(mut map) = reader_routes.lock() {
                map.clear();
            }
        });

        let stdin_arc = Arc::new(Mutex::new(stdin));
        *guard = Some(WorkerSession {
            child,
            stdin: Arc::clone(&stdin_arc),
            routes: Arc::clone(&routes),
            stderr_tail: Arc::clone(&stderr_tail),
        });
        Ok((stdin_arc, routes, stderr_tail))
    }

    fn write_request(
        stdin: &Arc<Mutex<ChildStdin>>,
        req_id: &str,
        action: &str,
        payload: Value,
    ) -> AppResult<()> {
        let req = WorkerRequestEnvelope {
            msg_type: "request",
            id: req_id,
            action,
            payload,
        };
        let line = serde_json::to_string(&req)
            .map_err(|e| AppError::Internal(format!("Failed to serialize LPR request: {e}")))?;

        let mut writer = stdin
            .lock()
            .map_err(|_| AppError::Internal("LPR stdin lock poisoned".to_string()))?;
        writeln!(writer, "{line}")
            .and_then(|_| writer.flush())
            .map_err(|e| AppError::Internal(format!("Failed writing to LPR worker: {e}")))
    }

    fn await_response<F>(
        rx: &mpsc::Receiver<WorkerOutputMessage>,
        stderr_tail: &StderrTail,
        on_progress: &mut F,
    ) -> AppResult<Value>
    where
        F: FnMut(String, u32, String),
    {
        loop {
            match rx.recv_timeout(Duration::from_millis(250)) {
                Ok(WorkerOutputMessage::Progress {
                    stage,
                    progress,
                    message,
                    ..
                }) => {
                    on_progress(stage, progress, message);
                }
                Ok(WorkerOutputMessage::Result {
                    ok, data, error, ..
                }) => {
                    if ok {
                        return Ok(data.unwrap_or(Value::Null));
                    }
                    let detail = error.map_or_else(
                        || "Unknown LPR runtime error".to_string(),
                        |e| {
                            if e.code == "CANCELLED" {
                                "CANCELLED".to_string()
                            } else {
                                e.message
                            }
                        },
                    );
                    if detail == "CANCELLED" {
                        return Err(AppError::InvalidOperation("Cancelled by user".to_string()));
                    }
                    return Err(AppError::InvalidOperation(detail));
                }
                Err(mpsc::RecvTimeoutError::Timeout) => continue,
                Err(mpsc::RecvTimeoutError::Disconnected) => {
                    let tail = stderr_tail
                        .lock()
                        .ok()
                        .filter(|ring| !ring.is_empty())
                        .map(|ring| ring.iter().cloned().collect::<Vec<_>>().join(" | "));
                    let message = match tail {
                        Some(summary) => format!("Python LPR worker closed unexpectedly: {summary}"),
                        None => "Python LPR worker closed unexpectedly".to_string(),
                    };
                    return Err(AppError::Internal(message));
                }
            }
        }
    }
}

/// Byte-safe line reader that survives Windows CP950/non-UTF-8 bytes in child streams.
fn read_lossy_lines<R: Read, F: FnMut(String)>(stream: R, mut on_line: F) {
    let mut reader = BufReader::new(stream);
    let mut buf = Vec::with_capacity(512);
    loop {
        buf.clear();
        match reader.read_until(b'\n', &mut buf) {
            Ok(0) => break,
            Ok(_) => {
                let text = String::from_utf8_lossy(&buf);
                let trimmed = text.trim();
                if !trimmed.is_empty() {
                    on_line(trimmed.to_string());
                }
            }
            Err(err) => {
                log::warn!("[lpr-worker] stream read stopped: {err}");
                break;
            }
        }
    }
}

fn resolve_runtime_dir() -> AppResult<PathBuf> {
    if let Ok(env_dir) = std::env::var("TRAFFIC_LPR_RUNTIME_DIR") {
        let p = PathBuf::from(env_dir);
        if p.join("traffic_lpr_runtime").is_dir() {
            return Ok(p);
        }
    }

    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            candidates.push(dir.join("traffic-lpr-runtime"));
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        candidates.push(cwd.join("traffic-lpr-runtime"));
        if let Some(parent) = cwd.parent() {
            candidates.push(parent.join("traffic-lpr-runtime"));
        }
    }

    for candidate in candidates {
        if candidate.join("traffic_lpr_runtime").is_dir() {
            return Ok(candidate);
        }
    }

    Err(AppError::NotFound(
        "LPR runtime directory (traffic-lpr-runtime) not found".to_string(),
    ))
}

fn resolve_python_executable(runtime_dir: &Path) -> PathBuf {
    if let Ok(py) = std::env::var("TRAFFIC_LPR_PYTHON") {
        let p = PathBuf::from(py);
        if p.exists() {
            return p;
        }
    }

    let local_venv = runtime_dir.join(".venv").join("Scripts").join("python.exe");
    if local_venv.exists() {
        return local_venv;
    }

    PathBuf::from("python")
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn lossy_line_reader_survives_invalid_utf8_bytes() {
        let raw: Vec<u8> = b"first line\n\xff\xfe\xfd invalid\nthird line\n".to_vec();
        let mut lines = Vec::new();
        read_lossy_lines(Cursor::new(raw), |line| lines.push(line));
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[0], "first line");
        assert!(lines[1].contains("invalid"));
        assert_eq!(lines[2], "third line");
    }

    #[test]
    #[ignore = "Requires local Python venv and ONNX/YOLO models"]
    fn e2e_worker_executes_status_and_frame_analysis() {
        let manager = LprWorkerManager::default();
        let status = manager
            .execute("status", serde_json::json!({}), |_, _, _| {})
            .expect("status command should succeed");
        assert_eq!(status.get("ready").and_then(|v| v.as_bool()), Some(true));

        let video_path = std::env::temp_dir().join("lpr_diag.mp4");
        if video_path.exists() {
            let mut progress_seen = 0u32;
            let res = manager
                .execute(
                    "analyze_frame",
                    serde_json::json!({
                        "videoPath": video_path.to_string_lossy(),
                        "timestampMs": 0,
                        "roiBox": null,
                        "profile": "fast"
                    }),
                    |_, pct, _| {
                        progress_seen = pct;
                    },
                )
                .expect("analyze_frame should succeed");
            assert_eq!(res.get("bestPlate").and_then(|v| v.as_str()), Some("AMK-0522"));
            assert_eq!(progress_seen, 100);
        }
        manager.shutdown();
    }
}
