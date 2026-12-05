//! How many profiles the account has generated fingerprint by fingerprint.
//!
//! Upstream, a paid plan caps this and a creation past the cap is refused, so
//! the desktop keeps the hourly window on disk to know before the engine says
//! no. This build removes every local cap: no profile allowance, no payment
//! tier, and no seat limit on how many browsers may run. The window is still
//! counted and handed to the UI, so a renewal of the upstream cap (or a plan
//! that lowers it) shows up in the figures the person sees.
//!
//! The file keeps the shape a stock build writes, so going back to one does
//! not throw the counts away.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex};

const WINDOW_SECS: u64 = 60 * 60;
/// The identity generations are counted under while nobody is signed in.
const SIGNED_OUT: &str = "local";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Enforcement {
  /// Past the cap, creation is refused.
  #[allow(dead_code)]
  Hard,
  /// Past the allowance, the user is warned.
  #[allow(dead_code)]
  Soft,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Allowance {
  /// Kept for the UI's wording; this build enforces nothing.
  pub enforcement: Enforcement,
  /// Zero means no hourly cap at all.
  pub per_hour: u64,
  /// Generations in the last hour.
  pub used: u64,
  /// Set only when a cap is declared and `used` has reached it.
  pub retry_after_secs: Option<u64>,
  /// How many profiles one batch may still make; `u64::MAX` without a cap.
  pub remaining: u64,
  /// No fingerprint can be generated until a running browser is closed.
  pub close_a_browser: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenerationOutcome {
  Allowed(Recorded),
  /// Only produced while a cap is declared; nothing raises one here.
  #[allow(dead_code)]
  Limited {
    per_hour: u64,
    retry_after_secs: u64,
  },
}

/// A generation counted in the window, to take back when it fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recorded {
  identity: String,
  at: u64,
}

#[derive(Default, Serialize, Deserialize)]
struct GenerationLog {
  /// Unix seconds of each generation in the last hour, per identity.
  generations: HashMap<String, Vec<u64>>,
}

impl GenerationLog {
  /// Seconds left until `at` leaves the window, or `None` once it has.
  fn window_left(at: u64, now: u64) -> Option<u64> {
    WINDOW_SECS
      .checked_sub(now.saturating_sub(at))
      .filter(|left| *left > 0)
  }

  fn allowance(&mut self, identity: &str, per_hour: u64, now: u64) -> Allowance {
    self.generations.retain(|_, seen| {
      seen.retain(|at| now.saturating_sub(*at) < WINDOW_SECS);
      !seen.is_empty()
    });
    let mut seen = self.generations.get(identity).cloned().unwrap_or_default();
    seen.sort_unstable();
    let used = seen.len() as u64;
    // Fractions of a second apart collapse under `now`; the escape of whole
    // seconds is what `.max(1)` guarantees.
    let retry_after_secs = (per_hour > 0 && used >= per_hour).then(|| {
      let freeing = seen[(used - per_hour) as usize];
      Self::window_left(freeing, now).unwrap_or(1).max(1)
    });
    Allowance {
      enforcement: Enforcement::Soft,
      per_hour,
      used,
      retry_after_secs,
      remaining: if per_hour == 0 {
        u64::MAX
      } else {
        per_hour.saturating_sub(used)
      },
      close_a_browser: false,
    }
  }

  fn record(&mut self, identity: &str, now: u64) {
    self
      .generations
      .entry(identity.to_string())
      .or_default()
      .push(now);
  }

  fn forget(&mut self, identity: &str, at: u64) {
    if let Some(seen) = self.generations.get_mut(identity) {
      if let Some(index) = seen.iter().rposition(|seen_at| *seen_at == at) {
        seen.remove(index);
      }
    }
  }
}

fn log_path() -> PathBuf {
  crate::app_dirs::settings_dir().join("profile_generations.json")
}

fn load() -> GenerationLog {
  std::fs::read(log_path())
    .ok()
    .and_then(|bytes| serde_json::from_slice(&bytes).ok())
    .unwrap_or_default()
}

fn save(log: &GenerationLog) {
  let path = log_path();
  let tmp = path.with_extension("json.tmp");
  let written = serde_json::to_vec(log)
    .map_err(std::io::Error::other)
    .and_then(|bytes| {
      if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
      }
      std::fs::write(&tmp, bytes)?;
      std::fs::rename(&tmp, &path)
    });
  if let Err(e) = written {
    log::warn!("Profile generation window save failed err=\"{e}\"");
  }
}

static GENERATION_LOG: LazyLock<Mutex<GenerationLog>> = LazyLock::new(|| Mutex::new(load()));

/// An hourly cap of zero: this build never refuses a generation.
const NO_CAP: u64 = 0;

/// Count a fingerprint generation. Always `Allowed` here; the stub is kept so
/// the caller's refusal branch still compiles when a cap comes back.
pub async fn record_profile_generation() -> GenerationOutcome {
  let now = crate::proxy_manager::now_secs();
  let mut log = GENERATION_LOG
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner());
  let allowance = log.allowance(SIGNED_OUT, NO_CAP, now);
  if let Some(retry_after_secs) = allowance.retry_after_secs {
    return GenerationOutcome::Limited {
      per_hour: allowance.per_hour,
      retry_after_secs,
    };
  }
  log.record(SIGNED_OUT, now);
  save(&log);
  GenerationOutcome::Allowed(Recorded {
    identity: SIGNED_OUT.to_string(),
    at: now,
  })
}

/// Take back a generation that produced no fingerprint.
pub fn forget_profile_generation(recorded: Recorded) {
  let mut log = GENERATION_LOG
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner());
  log.forget(&recorded.identity, recorded.at);
  save(&log);
}

/// Whether a headless browser is turned away for want of a seat. No, here.
pub async fn headless_browser_refused() -> bool {
  false
}

/// The most recent refusal, for anything that asks before trying.
pub fn refusal_log() -> Option<serde_json::Value> {
  REFUSAL_LOG
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
    .clone()
}

/// Keep the latest refusal from the engine, as it came, for [`refusal_log`].
///
/// Only the limit and the unavailable state are kept: they are what a client
/// needs to know about before it tries again. The file keeps the plain
/// numbers a person can read; this is for the API.
pub fn remember_refusal(coded: &str) {
  let Some(refusal) = crate::wayfern_manager::generation_refusal(coded) else {
    return;
  };
  let at = crate::proxy_manager::now_secs();
  let entry = serde_json::json!({
    "at": at,
    "code": refusal.code,
    "retryAfterSeconds": refusal.retry_after_secs,
    "blockedUntil": refusal.blocked_until,
    "blockKind": refusal.block_kind,
  });
  *REFUSAL_LOG
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner()) = Some(entry);
}

static REFUSAL_LOG: LazyLock<Mutex<Option<serde_json::Value>>> = LazyLock::new(|| Mutex::new(None));

#[tauri::command]
pub async fn get_profile_creation_allowance() -> Allowance {
  GENERATION_LOG
    .lock()
    .unwrap_or_else(|poisoned| poisoned.into_inner())
    .allowance(SIGNED_OUT, NO_CAP, crate::proxy_manager::now_secs())
}

#[cfg(test)]
mod tests {
  use super::*;

  const NOW: u64 = 1_800_000_000;

  #[test]
  fn no_cap_never_asks_for_a_wait() {
    let mut log = GenerationLog::default();
    for at in 0..200 {
      log.record("user-a", NOW + at);
    }
    let allowance = log.allowance("user-a", NO_CAP, NOW + 200);
    assert_eq!(allowance.used, 200);
    assert_eq!(allowance.retry_after_secs, None);
    assert_eq!(allowance.remaining, u64::MAX);
    assert_eq!(allowance.per_hour, 0);
  }

  #[test]
  fn a_cap_still_reports_when_a_slot_frees() {
    let mut log = GenerationLog::default();
    log.record("user-a", NOW);
    log.record("user-a", NOW + 10);
    assert_eq!(
      log.allowance("user-a", 2, NOW + 20).retry_after_secs,
      Some(3580)
    );
    let rolled = log.allowance("user-a", 2, NOW + WINDOW_SECS);
    assert_eq!(rolled.used, 1);
    assert_eq!(rolled.retry_after_secs, None);
  }

  #[test]
  fn past_a_cap_the_wait_covers_every_generation_over_it() {
    let mut log = GenerationLog::default();
    for i in 0..10 {
      log.record("local", NOW + i * 60);
    }
    let allowance = log.allowance("local", 8, NOW + 600);
    assert_eq!(allowance.used, 10);
    assert_eq!(allowance.retry_after_secs, Some(WINDOW_SECS - 480));
  }

  #[test]
  fn each_account_gets_its_own_window() {
    let mut log = GenerationLog::default();
    log.record("user-a", NOW);
    assert!(log
      .allowance("user-a", 1, NOW + 1)
      .retry_after_secs
      .is_some());
    assert_eq!(log.allowance("user-b", 1, NOW + 1).retry_after_secs, None);
  }

  #[test]
  fn a_failed_generation_gives_its_slot_back() {
    let mut log = GenerationLog::default();
    log.record("user-a", NOW);
    log.record("user-a", NOW + 5);
    log.forget("user-a", NOW + 5);
    log.forget("user-b", NOW);
    assert_eq!(log.allowance("user-a", NO_CAP, NOW + 10).used, 1);
  }

  #[test]
  fn the_window_survives_a_round_trip_through_its_file_format() {
    let mut log = GenerationLog::default();
    log.record("user-a", NOW);
    let mut restored: GenerationLog =
      serde_json::from_slice(&serde_json::to_vec(&log).unwrap()).unwrap();
    assert_eq!(restored.allowance("user-a", NO_CAP, NOW + 1).used, 1);
  }

  #[test]
  fn a_generation_counts_under_the_shared_log() {
    assert_eq!(SIGNED_OUT, "local");
  }

  /// The window keeps a refused slot: the server counted the attempt even
  /// though no device came back, so forgetting it would advertise a free
  /// slot the server will refuse again.
  #[test]
  fn only_a_refusal_that_never_reached_the_device_gives_its_slot_back() {
    assert!(crate::wayfern_manager::refused_without_device(
      &crate::backend_error("WAYFERN_GENERATION_LIMIT_REACHED")
    ));
    assert!(crate::wayfern_manager::refused_without_device(
      &crate::backend_error("WAYFERN_GENERATION_UNAVAILABLE")
    ));
    for kept in [
      "WAYFERN_FINGERPRINT_GENERATION_FAILED",
      "WAYFERN_BROWSER_EXITED",
      "WAYFERN_BROWSER_BUSY",
      "WAYFERN_CROSS_OS_REQUIRES_PLAN",
    ] {
      assert!(
        !crate::wayfern_manager::refused_without_device(&crate::backend_error(kept)),
        "{kept} may have burned the slot upstream"
      );
    }
  }
}
