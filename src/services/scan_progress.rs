use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc,
};
use tokio::sync::mpsc::{unbounded_channel, UnboundedReceiver, UnboundedSender};

const MAX_LINES: usize = 500;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogKind {
    Info,
    Ok,
    Error,
    Summary,
}

impl LogKind {
    pub fn css(self) -> &'static str {
        match self {
            LogKind::Info => "scan-line",
            LogKind::Ok => "scan-line scan-ok",
            LogKind::Error => "scan-line scan-error",
            LogKind::Summary => "scan-line scan-summary",
        }
    }
}

pub enum ScanEvent {
    Total(usize),
    Progress(usize),
    Line(LogKind, String),
    Finished { cancelled: bool },
}

#[derive(Clone)]
pub struct LogLine {
    pub id: u64,
    pub kind: LogKind,
    pub text: String,
}

/// État affiché par la popin (stocké dans un signal global).
#[derive(Default)]
pub struct ScanState {
    pub open: bool,
    pub running: bool,
    pub cancelling: bool,
    pub cancelled: bool,
    pub title: String,
    pub folder: String,
    pub total: usize,
    pub done: usize,
    pub lines: Vec<LogLine>,
    pub next_id: u64,
    pub cancel: Option<Arc<AtomicBool>>,
}

impl ScanState {
    pub fn apply(&mut self, ev: ScanEvent) {
        match ev {
            ScanEvent::Total(n) => self.total = n,
            ScanEvent::Progress(n) => self.done = n,
            ScanEvent::Line(kind, text) => {
                self.next_id += 1;
                self.lines.push(LogLine { id: self.next_id, kind, text });
                if self.lines.len() > MAX_LINES {
                    let extra = self.lines.len() - MAX_LINES;
                    self.lines.drain(..extra);
                }
            }
            ScanEvent::Finished { cancelled } => {
                self.running = false;
                self.cancelling = false;
                self.cancelled = cancelled;
            }
        }
    }

    pub fn request_cancel(&mut self) {
        if let Some(c) = &self.cancel {
            c.store(true, Ordering::Relaxed);
        }
        self.cancelling = true;
    }
}

/// Envoyé au scanner : utilisable depuis n'importe quel thread (spawn_blocking, etc.).
#[derive(Clone)]
pub struct ScanReporter {
    tx: UnboundedSender<ScanEvent>,
    cancel: Arc<AtomicBool>,
}

impl ScanReporter {
    pub fn new() -> (Self, UnboundedReceiver<ScanEvent>, Arc<AtomicBool>) {
        let (tx, rx) = unbounded_channel();
        let cancel = Arc::new(AtomicBool::new(false));
        (Self { tx, cancel: cancel.clone() }, rx, cancel)
    }

    /// Reporter sans interface : les messages vont seulement dans la console.
    pub fn silent() -> Self {
        Self::new().0
    }

    fn send(&self, ev: ScanEvent) {
        let _ = self.tx.send(ev);
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    pub fn total(&self, n: usize) {
        self.send(ScanEvent::Total(n));
    }

    pub fn progress(&self, done: usize) {
        self.send(ScanEvent::Progress(done));
    }

    fn line(&self, kind: LogKind, text: String) {
        println!("{text}"); // la console garde tous les messages
        self.send(ScanEvent::Line(kind, text));
    }

    pub fn info(&self, text: impl Into<String>) {
        self.line(LogKind::Info, text.into());
    }
    pub fn ok(&self, text: impl Into<String>) {
        self.line(LogKind::Ok, text.into());
    }
    pub fn error(&self, text: impl Into<String>) {
        self.line(LogKind::Error, text.into());
    }
    pub fn summary(&self, text: impl Into<String>) {
        self.line(LogKind::Summary, text.into());
    }

    pub fn finished(&self) {
        self.send(ScanEvent::Finished { cancelled: self.is_cancelled() });
    }
}