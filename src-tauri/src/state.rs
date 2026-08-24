use serde::{Deserialize, Serialize};

pub const CONCEPT_MIN_CHARS: usize = 10;
const HEARTBEAT_CAP_MS: u64 = 5_000;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Config {
    pub writing_minutes: u64,
    pub min_chars: u64,
    pub release_minutes: u64,
    pub idle_timeout_secs: u64,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            writing_minutes: 5,
            min_chars: 300,
            release_minutes: 30,
            idle_timeout_secs: 30,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: String,
    pub concept: String,
    pub essay: String,
    pub started_at: i64,
    pub completed_at: Option<i64>,
    pub abandoned: bool,
    pub chars: u64,
    pub writing_ms: u64,
    pub released_until: Option<i64>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Phase {
    Sealed,
    Intake,
    Writing { writing_ms: u64, last_tick_ms: i64 },
    Released { until_ms: i64 },
}

#[derive(Debug, Clone, Serialize)]
pub struct StatsView {
    pub today_completed: u64,
    pub streak_days: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct StatusView {
    pub phase: &'static str,
    pub remaining_ms: u64,
    pub writing_ms: u64,
    pub paused: bool,
    pub min_chars: u64,
    pub concept_min_chars: u64,
    pub config: Config,
    pub stats: StatsView,
    pub save_warning: bool,
}

#[derive(Debug)]
pub struct TransitionError(pub String);

impl std::fmt::Display for TransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for TransitionError {}

pub struct Gate {
    pub phase: Phase,
    pub sessions: Vec<Session>,
    pub config: Config,
}

impl Gate {
    pub fn new(config: Config, mut sessions: Vec<Session>, now_ms: i64) -> Self {
        for s in sessions.iter_mut() {
            if s.completed_at.is_none() && !s.abandoned {
                s.abandoned = true;
            }
        }
        let phase = sessions
            .iter()
            .filter_map(|s| s.released_until)
            .max()
            .filter(|&until| until > now_ms)
            .map(|until| Phase::Released { until_ms: until })
            .unwrap_or(Phase::Sealed);
        Gate { phase, sessions, config }
    }

    fn writing_target_ms(&self) -> u64 {
        self.config.writing_minutes * 60_000
    }

    pub fn status(&self, now_ms: i64, typing_active: Option<bool>) -> StatusView {
        let (phase, remaining_ms, writing_ms, paused) = match &self.phase {
            Phase::Sealed => ("sealed", 0, 0, false),
            Phase::Intake => ("intake", self.writing_target_ms(), 0, false),
            Phase::Writing { writing_ms, .. } => (
                "writing",
                self.writing_target_ms().saturating_sub(*writing_ms),
                *writing_ms,
                typing_active == Some(false),
            ),
            Phase::Released { until_ms } => {
                ("released", (*until_ms - now_ms).max(0) as u64, 0, false)
            }
        };
        StatusView {
            phase,
            remaining_ms,
            writing_ms,
            paused,
            min_chars: self.config.min_chars,
            concept_min_chars: CONCEPT_MIN_CHARS as u64,
            config: self.config,
            stats: StatsView { today_completed: 0, streak_days: 0 },
            save_warning: false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(crate) fn now_base() -> i64 {
        1_700_000_000_000
    }

    pub(crate) fn ses(id: &str, completed_at: Option<i64>, released_until: Option<i64>) -> Session {
        Session {
            id: id.into(),
            concept: "概念".repeat(8),
            essay: String::new(),
            started_at: now_base(),
            completed_at,
            abandoned: false,
            chars: 300,
            writing_ms: 300_000,
            released_until,
        }
    }

    #[test]
    fn new_recovers_active_release() {
        let until = now_base() + 10_000;
        let g = Gate::new(Config::default(), vec![ses("a", Some(now_base()), Some(until))], now_base());
        assert_eq!(g.phase, Phase::Released { until_ms: until });
    }

    #[test]
    fn new_marks_interrupted_writing_abandoned() {
        let g = Gate::new(Config::default(), vec![ses("a", None, None)], now_base());
        assert!(g.sessions[0].abandoned);
        assert_eq!(g.phase, Phase::Sealed);
    }
}
