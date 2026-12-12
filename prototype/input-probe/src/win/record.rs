//! File SPSC sans verrou entre le hook (producteur) et le collecteur (consommateur).

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};

/// Origine d'un événement.
pub const SRC_PHYSICAL: u8 = 0;
pub const SRC_INJECTED: u8 = 1;
pub const SRC_BENCH: u8 = 2;

/// Résultat enregistré : codes 0 à 6 = `limiter::Reason`, puis :
pub const OUT_INJECTED: u8 = 7;
pub const OUT_SCOPE: u8 = 8;
pub const OUT_RELEASE: u8 = 9;
pub const OUT_NOT_LIMITED: u8 = 10;

#[derive(Clone, Copy, Debug)]
#[repr(C)]
pub struct Record {
    /// Instant QPC à l'entrée du callback.
    pub ticks: i64,
    /// Temps passé dans le callback jusqu'à la décision, en nanosecondes.
    pub cb_ns: u32,
    /// 1 = appui, 0 = relâchement.
    pub press: u8,
    /// 0 = gauche, 1 = droit.
    pub button: u8,
    pub source: u8,
    pub outcome: u8,
    /// 1 si l'événement a été supprimé.
    pub blocked: u8,
}

impl Record {
    pub const ZERO: Record = Record {
        ticks: 0,
        cb_ns: 0,
        press: 0,
        button: 0,
        source: 0,
        outcome: 0,
        blocked: 0,
    };
}

const CAP: usize = 1 << 16;
const MASK: usize = CAP - 1;

pub struct Ring {
    buf: [UnsafeCell<Record>; CAP],
    head: AtomicUsize,
    tail: AtomicUsize,
    dropped: AtomicU64,
}

// SAFETY: un seul producteur (le thread du hook) écrit les cases entre `tail` et `head` ;
// un seul consommateur les lit après la publication de `head` (Release/Acquire).
unsafe impl Sync for Ring {}

impl Ring {
    pub const fn new() -> Self {
        Ring {
            buf: [const { UnsafeCell::new(Record::ZERO) }; CAP],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            dropped: AtomicU64::new(0),
        }
    }

    /// Producteur unique. Sans allocation ; si la file est pleine, l'enregistrement est perdu et compté.
    #[inline]
    pub fn push(&self, r: Record) {
        let h = self.head.load(Ordering::Relaxed);
        let t = self.tail.load(Ordering::Acquire);
        if h.wrapping_sub(t) >= CAP {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        // SAFETY: la case h & MASK n'est pas lue par le consommateur tant que head n'est pas publié.
        unsafe {
            *self.buf[h & MASK].get() = r;
        }
        self.head.store(h.wrapping_add(1), Ordering::Release);
    }

    /// Consommateur unique.
    pub fn drain(&self, out: &mut Vec<Record>) {
        let t = self.tail.load(Ordering::Relaxed);
        let h = self.head.load(Ordering::Acquire);
        let mut i = t;
        while i != h {
            // SAFETY: les cases entre tail et head ont été publiées par le producteur.
            out.push(unsafe { *self.buf[i & MASK].get() });
            i = i.wrapping_add(1);
        }
        self.tail.store(h, Ordering::Release);
    }

    pub fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }
}

impl Default for Ring {
    fn default() -> Self {
        Self::new()
    }
}
