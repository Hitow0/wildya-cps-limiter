//! Coût du processus : temps processeur et mémoire (T7).

use windows_sys::Win32::Foundation::FILETIME;
use windows_sys::Win32::System::ProcessStatus::{GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetProcessTimes};

pub struct Usage {
    /// Temps processeur cumulé (noyau + utilisateur), en secondes.
    pub cpu_s: f64,
    pub working_set_mb: f64,
    pub peak_working_set_mb: f64,
}

fn ft(f: &FILETIME) -> f64 {
    ((u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime)) as f64 / 1e7
}

pub fn usage() -> Usage {
    let zero = FILETIME {
        dwLowDateTime: 0,
        dwHighDateTime: 0,
    };
    let (mut c, mut e, mut k, mut u) = (zero, zero, zero, zero);
    let mut m: PROCESS_MEMORY_COUNTERS = unsafe { std::mem::zeroed() };
    m.cb = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: pseudo-handle du processus courant et structures locales.
    unsafe {
        let p = GetCurrentProcess();
        GetProcessTimes(p, &mut c, &mut e, &mut k, &mut u);
        GetProcessMemoryInfo(p, &mut m, m.cb);
    }
    Usage {
        cpu_s: ft(&k) + ft(&u),
        working_set_mb: m.WorkingSetSize as f64 / 1_048_576.0,
        peak_working_set_mb: m.PeakWorkingSetSize as f64 / 1_048_576.0,
    }
}
