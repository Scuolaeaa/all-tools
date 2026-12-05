//! Arka plan işleri: kuyruk, eşzamanlılık sınırı, ilerleme bildirimi ve iptal.

use std::{
    collections::HashMap,
    future::Future,
    path::Path,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, State};
use tokio::sync::Semaphore;
use tokio_util::sync::CancellationToken;

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum JobState {
    Queued,
    Running,
    Done,
    Error,
    Cancelled,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobEvent {
    pub id: String,
    pub tool: String,
    pub title: String,
    pub state: JobState,
    pub progress: Option<f64>,
    pub message: Option<String>,
    pub outputs: Vec<String>,
}

/// Başarıyla biten bir işin sonucu.
#[derive(Default)]
pub struct Done {
    pub outputs: Vec<String>,
    pub message: Option<String>,
}

impl Done {
    pub fn files<I, P>(files: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        Self {
            outputs: files.into_iter().map(|p| p.as_ref().to_string_lossy().into_owned()).collect(),
            message: None,
        }
    }

    pub fn msg(m: impl Into<String>) -> Self {
        Self { outputs: vec![], message: Some(m.into()) }
    }

    pub fn with_msg(mut self, m: impl Into<String>) -> Self {
        self.message = Some(m.into());
        self
    }
}

/// Hangi kaynak havuzundan sıra bekleneceği.
#[derive(Clone, Copy)]
pub enum Lane {
    /// Yoğun CPU işi (FFmpeg, görsel toplu işlem, AI)
    Cpu,
    /// Ağ indirmeleri
    Net,
}

pub struct JobCtx {
    pub id: String,
    token: CancellationToken,
    app: AppHandle,
    tool: String,
    title: String,
    last: Mutex<Option<Instant>>,
}

impl JobCtx {
    fn event(&self, state: JobState, progress: Option<f64>, message: Option<String>, outputs: Vec<String>) -> JobEvent {
        JobEvent {
            id: self.id.clone(),
            tool: self.tool.clone(),
            title: self.title.clone(),
            state,
            progress,
            message,
            outputs,
        }
    }

    fn emit(&self, ev: JobEvent) {
        let _ = self.app.emit("job", ev);
    }

    /// İlerleme bildirir. Arayüzü boğmamak için en fazla ~10 kez/sn gönderilir.
    pub fn progress(&self, p: Option<f64>, message: Option<String>) {
        let now = Instant::now();
        {
            let mut last = self.last.lock().unwrap();
            if let Some(l) = *last {
                if now.duration_since(l) < Duration::from_millis(100) {
                    return;
                }
            }
            *last = Some(now);
        }
        self.emit(self.event(JobState::Running, p.map(|v| v.clamp(0.0, 1.0)), message, vec![]));
    }

    pub fn cancelled(&self) -> bool {
        self.token.is_cancelled()
    }
}

#[derive(Clone)]
pub struct Jobs {
    app: AppHandle,
    tokens: Arc<Mutex<HashMap<String, CancellationToken>>>,
    cpu: Arc<Semaphore>,
    net: Arc<Semaphore>,
}

impl Jobs {
    pub fn new(app: AppHandle) -> Self {
        let cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(4);
        Self {
            app,
            tokens: Default::default(),
            // FFmpeg ve rayon zaten tüm çekirdekleri kullanır; az sayıda paralel iş en verimlisi.
            cpu: Arc::new(Semaphore::new((cores / 4).clamp(1, 3))),
            net: Arc::new(Semaphore::new(4)),
        }
    }

    /// İşi kuyruğa ekler ve kimliğini hemen döndürür.
    pub fn spawn<F, Fut>(&self, tool: &str, title: impl Into<String>, lane: Lane, f: F) -> String
    where
        F: FnOnce(Arc<JobCtx>) -> Fut + Send + 'static,
        Fut: Future<Output = anyhow::Result<Done>> + Send + 'static,
    {
        let id = uuid::Uuid::new_v4().to_string();
        let token = CancellationToken::new();
        self.tokens.lock().unwrap().insert(id.clone(), token.clone());
        let ctx = Arc::new(JobCtx {
            id: id.clone(),
            token: token.clone(),
            app: self.app.clone(),
            tool: tool.into(),
            title: title.into(),
            last: Mutex::new(None),
        });
        ctx.emit(ctx.event(JobState::Queued, None, None, vec![]));

        let sem = match lane {
            Lane::Cpu => self.cpu.clone(),
            Lane::Net => self.net.clone(),
        };
        let tokens = self.tokens.clone();

        tauri::async_runtime::spawn(async move {
            let permit = tokio::select! {
                p = sem.acquire_owned() => p.ok(),
                _ = token.cancelled() => None,
            };

            let ev = if token.is_cancelled() {
                ctx.event(JobState::Cancelled, None, None, vec![])
            } else {
                ctx.emit(ctx.event(JobState::Running, None, None, vec![]));
                // İptal edilince gelecek düşürülür; alt süreçler kill_on_drop ile sonlanır.
                let res = tokio::select! {
                    r = f(ctx.clone()) => Some(r),
                    _ = token.cancelled() => None,
                };
                match res {
                    _ if token.is_cancelled() => ctx.event(JobState::Cancelled, None, None, vec![]),
                    None => ctx.event(JobState::Cancelled, None, None, vec![]),
                    Some(Ok(d)) => ctx.event(JobState::Done, Some(1.0), d.message, d.outputs),
                    Some(Err(e)) => ctx.event(JobState::Error, None, Some(format!("{e:#}")), vec![]),
                }
            };
            drop(permit);
            ctx.emit(ev);
            tokens.lock().unwrap().remove(&ctx.id);
        });

        id
    }

    pub fn cancel(&self, id: &str) {
        if let Some(t) = self.tokens.lock().unwrap().get(id) {
            t.cancel();
        }
    }
}

#[tauri::command]
pub fn cancel_job(jobs: State<'_, Jobs>, id: String) {
    jobs.cancel(&id);
}
