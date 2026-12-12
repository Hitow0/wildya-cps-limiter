//! File SPSC sans verrou entre le callback du hook (producteur) et le thread de statistiques
//! (consommateur). Si la file est pleine, l'enregistrement est perdu et compté ; la décision, elle,
//! a déjà été appliquée.

use std::cell::UnsafeCell;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};

use cps_engine::{Button, Reason};

/// Ce que le hook a fait d'un événement d'un bouton limité.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// Décidé par le moteur.
    Decided(Reason),
    /// Clic injecté par un logiciel : transmis, ni compté ni filtré (D4).
    Injected,
}

/// Contexte d'une décision du moteur, pour l'expliquer à l'écran. Que des entiers : la copie reste
/// triviale et le callback ne fait aucun calcul flottant de plus que la décision.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Detail {
    /// Appuis transmis par ce bouton dans ]t − 1000, t] après la décision.
    pub transmitted: u8,
    /// Limite en vigueur, en CPS.
    pub limit: u8,
    /// Debounce en vigueur, en microsecondes.
    pub debounce_us: u16,
    /// Pour un rebond, l'écart avec le front précédent ; pour un même tick, avec le dernier appui
    /// transmis. En microsecondes, `None` pour les autres raisons.
    pub cause_us: Option<u32>,
}

/// Un événement de bouton limité, tel que le hook l'a vu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Record {
    /// Instant QPC à l'entrée du callback.
    pub ticks: i64,
    /// Temps passé dans le callback jusqu'à la décision, en nanosecondes.
    pub callback_ns: u32,
    pub button: Button,
    pub press: bool,
    pub kind: Kind,
    /// Contexte de la décision ; vide pour un clic injecté.
    pub detail: Detail,
}

impl Record {
    const EMPTY: Record = Record {
        ticks: 0,
        callback_ns: 0,
        button: Button::Left,
        press: false,
        kind: Kind::Injected,
        detail: Detail {
            transmitted: 0,
            limit: 0,
            debounce_us: 0,
            cause_us: None,
        },
    };
}

/// Capacité : 16 384 enregistrements, plusieurs secondes de clics même à des milliers par seconde.
pub(crate) const CAPACITY: usize = 1 << 14;
const CAP: usize = CAPACITY;
const MASK: usize = CAP - 1;

/// File à un producteur et un consommateur.
pub struct Ring {
    slots: [UnsafeCell<Record>; CAP],
    head: AtomicUsize,
    tail: AtomicUsize,
    dropped: AtomicU32,
}

impl std::fmt::Debug for Ring {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ring")
            .field("head", &self.head.load(Ordering::Relaxed))
            .field("tail", &self.tail.load(Ordering::Relaxed))
            .field("dropped", &self.dropped.load(Ordering::Relaxed))
            .finish()
    }
}

// SAFETY: un seul producteur écrit les cases entre `tail` et `head` avant de publier `head`
// (Release) ; un seul consommateur ne lit que les cases publiées (Acquire), puis rend la place en
// publiant `tail` (Release). Aucune case n'est lue et écrite en même temps.
unsafe impl Sync for Ring {}

impl Ring {
    pub const fn new() -> Self {
        Self {
            slots: [const { UnsafeCell::new(Record::EMPTY) }; CAP],
            head: AtomicUsize::new(0),
            tail: AtomicUsize::new(0),
            dropped: AtomicU32::new(0),
        }
    }

    /// Producteur unique (le thread du hook). Sans allocation, sans verrou.
    #[inline]
    pub fn push(&self, record: Record) {
        let head = self.head.load(Ordering::Relaxed);
        let tail = self.tail.load(Ordering::Acquire);
        if head.wrapping_sub(tail) >= CAP {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        if let Some(slot) = self.slots.get(head & MASK) {
            // SAFETY: la case `head` est libre (le consommateur ne lit qu'en deçà de `head`
            // publié) et seul ce producteur écrit.
            unsafe { *slot.get() = record };
        }
        self.head.store(head.wrapping_add(1), Ordering::Release);
    }

    /// Consommateur unique : ajoute à `out` tout ce qui a été publié.
    pub fn drain(&self, out: &mut Vec<Record>) {
        let tail = self.tail.load(Ordering::Relaxed);
        let head = self.head.load(Ordering::Acquire);
        let mut i = tail;
        while i != head {
            if let Some(slot) = self.slots.get(i & MASK) {
                // SAFETY: les cases entre `tail` et `head` ont été publiées par le producteur et
                // ne seront pas réécrites avant la publication du nouveau `tail`.
                out.push(unsafe { *slot.get() });
            }
            i = i.wrapping_add(1);
        }
        self.tail.store(head, Ordering::Release);
    }

    /// Enregistrements perdus parce que la file était pleine.
    pub fn dropped(&self) -> u32 {
        self.dropped.load(Ordering::Relaxed)
    }
}

impl Default for Ring {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(i: i64) -> Record {
        Record {
            ticks: i,
            ..Record::EMPTY
        }
    }

    #[test]
    fn fifo_and_overflow_counted() {
        let ring = Box::new(Ring::new());
        let mut out = Vec::new();
        for i in 0..10 {
            ring.push(record(i));
        }
        ring.drain(&mut out);
        assert_eq!(
            out.iter().map(|r| r.ticks).collect::<Vec<_>>(),
            (0..10).collect::<Vec<_>>()
        );
        out.clear();
        for i in 0..(CAP as i64 + 5) {
            ring.push(record(i));
        }
        assert_eq!(ring.dropped(), 5);
        ring.drain(&mut out);
        assert_eq!(out.len(), CAP);
        assert_eq!(out.last().map(|r| r.ticks), Some(CAP as i64 - 1));
    }

    #[test]
    fn producer_and_consumer_threads() {
        let ring: &'static Ring = Box::leak(Box::new(Ring::new()));
        let producer = std::thread::spawn(move || {
            for i in 0..200_000 {
                ring.push(record(i));
            }
        });
        let mut seen = Vec::new();
        while !producer.is_finished() {
            ring.drain(&mut seen);
        }
        let _ = producer.join();
        ring.drain(&mut seen);
        // Tout ce qui n'a pas été perdu arrive dans l'ordre.
        assert!(seen.windows(2).all(|w| w[0].ticks < w[1].ticks));
        assert_eq!(seen.len() as u32 + ring.dropped(), 200_000);
    }
}
