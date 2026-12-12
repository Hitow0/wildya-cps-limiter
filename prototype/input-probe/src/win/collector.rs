//! Collecteur : vide la file du hook, agrège les compteurs, écrit le CSV. Hors hook : peut allouer.

use super::clock;
use super::hook::RING;
use super::record::{self, Record};
use crate::limiter::Reason;
use std::collections::VecDeque;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

#[derive(Default, Clone)]
pub struct Tally {
    /// Appuis par origine : physique, injecté, banc.
    pub presses: [u64; 3],
    pub releases: [u64; 3],
    pub releases_blocked: u64,
    pub left_presses_all: u64,
    pub right_presses_all: u64,
    /// Appuis par résultat (codes de `record`).
    pub outcomes: [u64; 11],
    pub filtered_presses: u64,
    pub passed: u64,
    pub blocked: u64,
    /// Appuis filtrés de la dernière seconde : (instant ms, bloqué).
    recent: VecDeque<(f64, bool)>,
    pub peak_detected_1s: usize,
    pub peak_passed_1s: usize,
}

impl Tally {
    pub fn absorb(&mut self, r: &Record) {
        let src = (r.source as usize).min(2);
        if r.press == 1 {
            self.presses[src] += 1;
            if r.button == 0 {
                self.left_presses_all += 1;
            } else {
                self.right_presses_all += 1;
            }
            if let Some(c) = self.outcomes.get_mut(r.outcome as usize) {
                *c += 1;
            }
            if Reason::from_u8(r.outcome).is_some() {
                self.filtered_presses += 1;
                if r.blocked == 1 {
                    self.blocked += 1;
                } else {
                    self.passed += 1;
                }
                let t = clock::ticks_to_ms(r.ticks);
                self.recent.push_back((t, r.blocked == 1));
                while self.recent.front().is_some_and(|&(x, _)| x <= t - 1000.0) {
                    self.recent.pop_front();
                }
                self.peak_detected_1s = self.peak_detected_1s.max(self.recent.len());
                let passed = self.recent.iter().filter(|&&(_, b)| !b).count();
                self.peak_passed_1s = self.peak_passed_1s.max(passed);
            }
        } else {
            self.releases[src] += 1;
            if r.blocked == 1 {
                self.releases_blocked += 1;
            }
        }
    }

    /// (détectés, transmis, bloqués) sur la seconde glissante qui finit à `now_ms`.
    pub fn last_second(&self, now_ms: f64) -> (usize, usize, usize) {
        let mut d = 0;
        let mut b = 0;
        for &(t, blocked) in &self.recent {
            if t > now_ms - 1000.0 {
                d += 1;
                if blocked {
                    b += 1;
                }
            }
        }
        (d, d - b, b)
    }
}

pub struct Collector {
    stop: Arc<AtomicBool>,
    handle: Option<JoinHandle<()>>,
    pub tally: Arc<Mutex<Tally>>,
}

fn csv_line(w: &mut impl Write, r: &Record) -> std::io::Result<()> {
    let outcome = match Reason::from_u8(r.outcome) {
        Some(reason) => reason.label(),
        None => match r.outcome {
            record::OUT_INJECTED => "injecté, ignoré",
            record::OUT_SCOPE => "hors périmètre",
            record::OUT_RELEASE => "relâchement",
            record::OUT_NOT_LIMITED => "bouton non limité",
            _ => "?",
        },
    };
    let src = match r.source {
        record::SRC_PHYSICAL => "physique",
        record::SRC_INJECTED => "injecté",
        _ => "banc",
    };
    writeln!(
        w,
        "{:.3};{};{};{};{};{};{:.2}",
        clock::ticks_to_ms(r.ticks),
        if r.press == 1 {
            "appui"
        } else {
            "relâchement"
        },
        if r.button == 0 { "gauche" } else { "droit" },
        src,
        if r.blocked == 1 {
            "bloqué"
        } else {
            "transmis"
        },
        outcome,
        f64::from(r.cb_ns) / 1000.0
    )
}

impl Collector {
    pub fn start(csv: Option<File>) -> Collector {
        let stop = Arc::new(AtomicBool::new(false));
        let tally = Arc::new(Mutex::new(Tally::default()));
        let (s2, t2) = (stop.clone(), tally.clone());
        let handle = std::thread::Builder::new()
            .name("wcl-collector".into())
            .spawn(move || {
                let mut w = csv.map(BufWriter::new);
                if let Some(w) = w.as_mut() {
                    let _ = writeln!(w, "t_ms;evenement;bouton;origine;decision;raison;hook_us");
                }
                let mut buf = Vec::with_capacity(4096);
                loop {
                    let last = s2.load(Ordering::SeqCst);
                    buf.clear();
                    RING.drain(&mut buf);
                    if !buf.is_empty() {
                        if let Ok(mut t) = t2.lock() {
                            for r in &buf {
                                t.absorb(r);
                            }
                        }
                        if let Some(w) = w.as_mut() {
                            for r in &buf {
                                let _ = csv_line(w, r);
                            }
                        }
                    }
                    if last {
                        break;
                    }
                    std::thread::sleep(Duration::from_millis(10));
                }
                if let Some(mut w) = w {
                    let _ = w.flush();
                }
            })
            .expect("thread collecteur");
        Collector {
            stop,
            handle: Some(handle),
            tally,
        }
    }

    pub fn snapshot(&self) -> Tally {
        self.tally.lock().map(|t| t.clone()).unwrap_or_default()
    }

    /// Attend que tout ce que le hook a publié soit agrégé, puis renvoie le total.
    pub fn settle(&self) -> Tally {
        std::thread::sleep(Duration::from_millis(60));
        self.snapshot()
    }

    pub fn finish(mut self) -> Tally {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
        self.snapshot()
    }
}
