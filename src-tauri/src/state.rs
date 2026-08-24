use chrono::{Local, TimeZone};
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

    pub fn start_intake(&mut self) -> Result<(), TransitionError> {
        match self.phase {
            Phase::Sealed => {
                self.phase = Phase::Intake;
                Ok(())
            }
            _ => Err(TransitionError("只有封闭状态可以开始申请".into())),
        }
    }

    pub fn cancel_intake(&mut self) -> Result<(), TransitionError> {
        match self.phase {
            Phase::Intake => {
                self.phase = Phase::Sealed;
                Ok(())
            }
            _ => Err(TransitionError("只有概念输入状态可以返回".into())),
        }
    }

    pub fn begin_writing(&mut self, now_ms: i64, concept: &str) -> Result<(), TransitionError> {
        match self.phase {
            Phase::Intake => {}
            _ => return Err(TransitionError("只有概念输入状态可以开始写作".into())),
        }
        if concept.chars().count() < CONCEPT_MIN_CHARS {
            return Err(TransitionError(format!("概念至少 {} 个字", CONCEPT_MIN_CHARS)));
        }
        let session = Session {
            id: format!("{}-{}", now_ms, self.sessions.len()),
            concept: concept.trim().to_string(),
            essay: String::new(),
            started_at: now_ms,
            completed_at: None,
            abandoned: false,
            chars: 0,
            writing_ms: 0,
            released_until: None,
        };
        self.sessions.push(session);
        self.phase = Phase::Writing { writing_ms: 0, last_tick_ms: now_ms };
        Ok(())
    }

    pub fn heartbeat(&mut self, now_ms: i64, typing_active: bool) -> Result<(), TransitionError> {
        let Phase::Writing { writing_ms, last_tick_ms } = self.phase else {
            return Err(TransitionError("只有写作状态接受心跳".into()));
        };
        let delta = (now_ms - last_tick_ms).max(0) as u64;
        let acc = if typing_active {
            writing_ms + delta.min(HEARTBEAT_CAP_MS)
        } else {
            writing_ms
        };
        self.phase = Phase::Writing { writing_ms: acc, last_tick_ms: now_ms };
        Ok(())
    }

    pub fn complete(&mut self, now_ms: i64, essay: &str) -> Result<(), TransitionError> {
        let Phase::Writing { writing_ms, .. } = self.phase else {
            return Err(TransitionError("只有写作状态可以申请放行".into()));
        };
        let target = self.writing_target_ms();
        if writing_ms < target {
            return Err(TransitionError(format!(
                "有效写作时长不足：{} / {} ms",
                writing_ms, target
            )));
        }
        let chars = essay.chars().count() as u64;
        if chars < self.config.min_chars {
            return Err(TransitionError(format!(
                "字数不足：{} / {}",
                chars, self.config.min_chars
            )));
        }
        let until = now_ms + (self.config.release_minutes as i64) * 60_000;
        let session = self.sessions.last_mut().expect("写作阶段必有最新会话");
        session.essay = essay.trim().to_string();
        session.chars = chars;
        session.writing_ms = writing_ms;
        session.completed_at = Some(now_ms);
        session.released_until = Some(until);
        self.phase = Phase::Released { until_ms: until };
        Ok(())
    }

    pub fn abandon(&mut self) -> Result<(), TransitionError> {
        let Phase::Writing { writing_ms, .. } = self.phase else {
            return Err(TransitionError("只有写作状态可以放弃".into()));
        };
        if let Some(s) = self.sessions.last_mut() {
            s.abandoned = true;
            s.writing_ms = writing_ms;
        }
        self.phase = Phase::Sealed;
        Ok(())
    }

    pub fn seal_early(&mut self, now_ms: i64) -> Result<(), TransitionError> {
        let Phase::Released { until_ms } = self.phase else {
            return Err(TransitionError("只有放行状态可以提前封闭".into()));
        };
        if let Some(s) = self.sessions.last_mut() {
            if s.released_until == Some(until_ms) {
                s.released_until = Some(now_ms);
            }
        }
        self.phase = Phase::Sealed;
        Ok(())
    }

    pub fn settle(&mut self, now_ms: i64) {
        if let Phase::Released { until_ms } = self.phase {
            if now_ms >= until_ms {
                self.phase = Phase::Sealed;
            }
        }
    }

    pub fn stats(&self, now_ms: i64) -> StatsView {
        let Some(today) = Local
            .timestamp_millis_opt(now_ms)
            .single()
            .map(|d| d.date_naive())
        else {
            return StatsView { today_completed: 0, streak_days: 0 };
        };
        let mut days: Vec<chrono::NaiveDate> = self
            .sessions
            .iter()
            .filter(|s| s.completed_at.is_some())
            .filter_map(|s| {
                Local
                    .timestamp_millis_opt(s.completed_at.unwrap())
                    .single()
                    .map(|d| d.date_naive())
            })
            .collect();
        days.sort();
        days.dedup();
        let today_completed = self
            .sessions
            .iter()
            .filter(|s| s.completed_at.is_some())
            .filter_map(|s| {
                Local
                    .timestamp_millis_opt(s.completed_at.unwrap())
                    .single()
                    .map(|d| d.date_naive())
            })
            .filter(|&d| d == today)
            .count() as u64;
        let start = if days.contains(&today) {
            Some(today)
        } else {
            today.pred_opt()
        };
        let mut streak = 0u64;
        if let Some(mut d) = start {
            while days.contains(&d) {
                streak += 1;
                d = d.pred_opt().unwrap();
            }
        }
        StatsView { today_completed, streak_days: streak }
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
            stats: self.stats(now_ms),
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

    fn gate() -> Gate {
        Gate::new(Config::default(), vec![], now_base())
    }

    #[test]
    fn begin_writing_enforces_concept_min_chars() {
        let mut g = gate();
        g.start_intake().unwrap();
        assert!(g.begin_writing(now_base(), "太短").is_err());
        assert_eq!(g.phase, Phase::Intake);
        assert!(g.begin_writing(now_base(), &"困".repeat(10)).is_ok());
        assert!(matches!(g.phase, Phase::Writing { writing_ms: 0, .. }));
        assert_eq!(g.sessions.len(), 1);
    }

    #[test]
    fn cancel_intake_returns_to_sealed() {
        let mut g = gate();
        g.start_intake().unwrap();
        g.cancel_intake().unwrap();
        assert_eq!(g.phase, Phase::Sealed);
    }

    #[test]
    fn illegal_entry_transitions_rejected() {
        let mut g = gate();
        assert!(g.begin_writing(now_base(), &"困".repeat(10)).is_err());
        assert!(g.cancel_intake().is_err());
        let mut g2 = gate();
        g2.start_intake().unwrap();
        assert!(g2.start_intake().is_err());
    }

    pub(crate) fn to_writing(g: &mut Gate) {
        g.start_intake().unwrap();
        g.begin_writing(now_base(), "浏览器 V8 沙箱逃逸 CVE 的利用链原理")
            .unwrap();
    }

    pub(crate) fn force_ms(g: &mut Gate, ms: u64) {
        g.phase = Phase::Writing { writing_ms: ms, last_tick_ms: now_base() };
    }

    pub(crate) fn essay(n: usize) -> String {
        "汉".repeat(n)
    }

    #[test]
    fn heartbeat_accrues_only_while_typing_with_cap() {
        let mut g = gate();
        to_writing(&mut g);
        g.heartbeat(now_base() + 1_000, true).unwrap();
        assert!(matches!(g.phase, Phase::Writing { writing_ms: 1000, .. }));
        g.heartbeat(now_base() + 2_000, false).unwrap();
        assert!(matches!(g.phase, Phase::Writing { writing_ms: 1000, .. }));
        g.heartbeat(now_base() + 62_000, true).unwrap(); // 60s 空档只累计 5s
        assert!(matches!(g.phase, Phase::Writing { writing_ms: 6000, .. }));
    }

    #[test]
    fn heartbeat_rejected_outside_writing() {
        let mut g = gate();
        assert!(g.heartbeat(now_base(), true).is_err());
    }

    #[test]
    fn complete_requires_time_then_chars() {
        let mut g = gate();
        to_writing(&mut g);
        force_ms(&mut g, 299_999);
        assert!(g.complete(now_base(), &essay(300)).is_err()); // 时长不足
        force_ms(&mut g, 300_000);
        assert!(g.complete(now_base(), &essay(299)).is_err()); // 字数不足
        g.complete(now_base(), &essay(300)).unwrap();
        match g.phase {
            Phase::Released { until_ms } => assert_eq!(until_ms, now_base() + 30 * 60_000),
            ref other => panic!("期望 Released，实际 {:?}", other),
        }
        let s = g.sessions.last().unwrap();
        assert_eq!(s.chars, 300);
        assert_eq!(s.completed_at, Some(now_base()));
        assert_eq!(s.released_until, Some(now_base() + 30 * 60_000));
    }

    #[test]
    fn status_shows_paused_when_idle() {
        let mut g = gate();
        to_writing(&mut g);
        g.heartbeat(now_base() + 1_000, false).unwrap();
        let v = g.status(now_base() + 1_000, Some(false));
        assert!(v.paused);
        assert_eq!(v.phase, "writing");
        let v2 = g.status(now_base() + 1_000, Some(true));
        assert!(!v2.paused);
    }

    pub(crate) fn ts_yesterday_local(t: i64) -> i64 {
        let d = Local
            .timestamp_millis_opt(t)
            .single()
            .unwrap()
            .date_naive()
            .pred_opt()
            .unwrap();
        d.and_hms_opt(12, 0, 0)
            .unwrap()
            .and_local_timezone(Local)
            .single()
            .unwrap()
            .timestamp_millis()
    }

    #[test]
    fn abandon_marks_session_and_seals() {
        let mut g = gate();
        to_writing(&mut g);
        force_ms(&mut g, 1234);
        g.abandon().unwrap();
        assert_eq!(g.phase, Phase::Sealed);
        let s = g.sessions.last().unwrap();
        assert!(s.abandoned);
        assert_eq!(s.writing_ms, 1234);
        assert!(s.completed_at.is_none());
    }

    #[test]
    fn seal_early_closes_release_window() {
        let mut g = gate();
        to_writing(&mut g);
        force_ms(&mut g, 300_000);
        g.complete(now_base(), &essay(300)).unwrap();
        let later = now_base() + 1000;
        g.seal_early(later).unwrap();
        assert_eq!(g.phase, Phase::Sealed);
        assert!(g.sessions.last().unwrap().released_until.unwrap() <= later);
    }

    #[test]
    fn settle_expires_release() {
        let mut g = gate();
        to_writing(&mut g);
        force_ms(&mut g, 300_000);
        g.complete(now_base(), &essay(300)).unwrap();
        g.settle(now_base() + 30 * 60_000);
        assert_eq!(g.phase, Phase::Sealed);
    }

    #[test]
    fn stats_today_and_streak() {
        let sessions = vec![
            ses("a", Some(now_base()), None),
            ses("b", Some(now_base() + 1000), None),
            ses("c", Some(ts_yesterday_local(now_base())), None),
        ];
        let g = Gate::new(Config::default(), sessions, now_base());
        let st = g.stats(now_base());
        assert_eq!(st.today_completed, 2);
        assert_eq!(st.streak_days, 2);
    }

    #[test]
    fn stats_streak_survives_day_without_session() {
        let g = Gate::new(
            Config::default(),
            vec![ses("c", Some(ts_yesterday_local(now_base())), None)],
            now_base(),
        );
        let st = g.stats(now_base());
        assert_eq!(st.today_completed, 0);
        assert_eq!(st.streak_days, 1);
    }

    #[test]
    fn status_carries_stats() {
        let g = Gate::new(Config::default(), vec![ses("a", Some(now_base()), None)], now_base());
        assert_eq!(g.status(now_base(), None).stats.today_completed, 1);
    }
}
