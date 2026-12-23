//! Temps passé dans le callback : histogramme sans verrou, cases de 1 µs jusqu'à 1 ms.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

const BUCKETS: usize = 1000;

/// Histogramme écrit par le callback, lu par l'hôte.
pub(crate) struct Latency {
    buckets: [AtomicU32; BUCKETS],
    over_1ms: AtomicU32,
    max_ns: AtomicU64,
    count: AtomicU64,
}

/// Résumé du temps passé dans le callback, en nanosecondes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct LatencySummary {
    pub count: u64,
    /// Borne haute de la case du 50e centile.
    pub p50_ns: u64,
    /// Borne haute de la case du 99e centile.
    pub p99_ns: u64,
    pub max_ns: u64,
    /// Appels de plus d'une milliseconde.
    pub over_1ms: u32,
}

impl Latency {
    pub(crate) const fn new() -> Self {
        Self {
            buckets: [const { AtomicU32::new(0) }; BUCKETS],
            over_1ms: AtomicU32::new(0),
            max_ns: AtomicU64::new(0),
            count: AtomicU64::new(0),
        }
    }

    #[inline]
    pub(crate) fn add(&self, ns: u64) {
        let index = usize::try_from(ns / 1000).unwrap_or(usize::MAX);
        match self.buckets.get(index) {
            Some(bucket) => bucket.fetch_add(1, Ordering::Relaxed),
            None => self.over_1ms.fetch_add(1, Ordering::Relaxed),
        };
        self.max_ns.fetch_max(ns, Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
    }

    pub(crate) fn reset(&self) {
        for bucket in &self.buckets {
            bucket.store(0, Ordering::Relaxed);
        }
        self.over_1ms.store(0, Ordering::Relaxed);
        self.max_ns.store(0, Ordering::Relaxed);
        self.count.store(0, Ordering::Relaxed);
    }

    pub(crate) fn summary(&self) -> LatencySummary {
        let count = self.count.load(Ordering::Relaxed);
        let max_ns = self.max_ns.load(Ordering::Relaxed);
        let percentile = |p: u64| -> u64 {
            if count == 0 {
                return 0;
            }
            let target = (count * p).div_ceil(100).max(1);
            let mut seen = 0u64;
            for (i, bucket) in self.buckets.iter().enumerate() {
                seen += u64::from(bucket.load(Ordering::Relaxed));
                if seen >= target {
                    return (i as u64 + 1) * 1000;
                }
            }
            max_ns
        };
        LatencySummary {
            count,
            p50_ns: percentile(50),
            p99_ns: percentile(99),
            max_ns,
            over_1ms: self.over_1ms.load(Ordering::Relaxed),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentiles_and_overflow() {
        let latency = Latency::new();
        assert_eq!(latency.summary(), LatencySummary::default());
        for _ in 0..98 {
            latency.add(2_500);
        }
        latency.add(40_000);
        latency.add(3_000_000);
        let s = latency.summary();
        assert_eq!(s.count, 100);
        assert_eq!(s.p50_ns, 3_000);
        assert_eq!(s.p99_ns, 41_000);
        assert_eq!(s.max_ns, 3_000_000);
        assert_eq!(s.over_1ms, 1);
        latency.reset();
        assert_eq!(latency.summary(), LatencySummary::default());
    }
}
