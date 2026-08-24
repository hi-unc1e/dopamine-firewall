# Dopamine Firewall 实施计划

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** 构建荣誉门闩版"多巴胺隔离防火墙"——Tauri 2 置顶小组件，冲动时必须输入困难概念并完成 5 分钟打字门控白描，才进入 30 分钟放行窗口。

**Architecture:** 全部门控状态机与校验在 Rust 侧（`state.rs` 纯逻辑 + `storage.rs` JSON 原子持久化 + `commands.rs` 薄门面），前端原生 TS 只是视图镜像，每秒 heartbeat/get_status 拉取 StatusView 重渲染动态文本。托盘常驻，关窗即隐藏。

**Tech Stack:** Tauri 2（tray-icon feature）、Rust 2021（serde/serde_json/chrono）、Vite + 原生 TypeScript、pnpm。

**Spec:** `docs/superpowers/specs/2026-08-24-dopamine-firewall-design.md`

## Global Constraints

- identifier：`com.dopamine-firewall.desktop`；productName：`Dopamine Firewall`；窗口标题：`多巴胺隔离防火墙`
- 窗口 420×560、`resizable: false`、`alwaysOnTop: true`、center
- 核心常量：`CONCEPT_MIN_CHARS = 10`，`HEARTBEAT_CAP_MS = 5000`，默认 `Config { writing_minutes: 5, min_chars: 300, release_minutes: 30, idle_timeout_secs: 30 }`
- 全部放行校验在 Rust 侧复核；前端仅展示。命令参数：Rust snake_case ↔ JS camelCase（Tauri 默认映射）
- Rust 依赖仅限：tauri(tray-icon)、serde、serde_json、chrono；不引入其他运行时依赖
- UI 文案中文；每步 `cargo test` / `pnpm build` 通过后才 commit
- 仓库根 = 工程根（`docs/` 与 `src/`、`src-tauri/` 并存）

---

### Task 1: 脚手架落地与工程重命名

**Files:**
- Create: 由 create-tauri-app 生成（vanilla-ts 模板）后合并到仓库根
- Overwrite: `package.json`、`src-tauri/Cargo.toml`、`src-tauri/tauri.conf.json`、`src-tauri/src/main.rs`、`src-tauri/src/lib.rs`、`src/main.ts`
- Delete: `src-tauri/src/commands.rs`（模板 greet 残留，若存在）

**Interfaces:**
- Produces: 可编译的空壳应用；`dopamine_firewall_lib::run()`；dist/ 产物目录（供 `generate_context!` 使用）

- [ ] **Step 1: 脚手架并合并到仓库根**

```bash
cd ~/Desktop/opt/Dopamine_Firewall
pnpm create tauri-app@latest scaffold-tmp --template vanilla-ts --manager pnpm --identifier com.dopamine-firewall.desktop --yes
rsync -a scaffold-tmp/ ./
rm -rf scaffold-tmp
pnpm install
```

Expected: 生成 `src/ index.html vite.config.ts tsconfig.json package.json src-tauri/` 等；`node_modules` 就绪。

- [ ] **Step 2: 重写 `src-tauri/tauri.conf.json`（整文件覆盖）**

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "Dopamine Firewall",
  "version": "0.1.0",
  "identifier": "com.dopamine-firewall.desktop",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "devUrl": "http://localhost:1420",
    "beforeBuildCommand": "pnpm build",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [
      {
        "title": "多巴胺隔离防火墙",
        "label": "main",
        "width": 420,
        "height": 560,
        "resizable": false,
        "alwaysOnTop": true,
        "center": true
      }
    ],
    "security": { "csp": null }
  },
  "bundle": {
    "active": true,
    "targets": "all",
    "icon": [
      "icons/32x32.png",
      "icons/128x128.png",
      "icons/128x128@2x.png",
      "icons/icon.icns",
      "icons/icon.ico"
    ]
  }
}
```

- [ ] **Step 3: 重写 `src-tauri/Cargo.toml`（整文件覆盖）**

```toml
[package]
name = "dopamine-firewall"
version = "0.1.0"
description = "多巴胺隔离防火墙：写完硬核白描，才放行网络"
edition = "2021"

[lib]
name = "dopamine_firewall_lib"
crate-type = ["staticlib", "cdylib", "rlib"]

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
tauri = { version = "2", features = ["tray-icon"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
chrono = { version = "0.4", default-features = false, features = ["clock", "std", "serde"] }
```

- [ ] **Step 4: 重写 `src-tauri/src/main.rs`、`src-tauri/src/lib.rs`（最小壳，后续任务再加 mod）**

`src-tauri/src/main.rs`：
```rust
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    dopamine_firewall_lib::run()
}
```

`src-tauri/src/lib.rs`：
```rust
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

删除 `src-tauri/src/commands.rs`（模板 greet；若存在）。

- [ ] **Step 5: 占位前端 `src/main.ts`（整文件覆盖）与 `index.html`**

`src/main.ts`：
```ts
console.log("dopamine firewall: frontend placeholder");
```

`index.html`（整文件覆盖）：
```html
<!doctype html>
<html lang="zh-CN">
  <head>
    <meta charset="UTF-8" />
    <link rel="stylesheet" href="/src/styles.css" />
    <title>多巴胺隔离防火墙</title>
  </head>
  <body>
    <div id="app"></div>
    <script type="module" src="/src/main.ts"></script>
  </body>
</html>
```

- [ ] **Step 6: 验证编译**

```bash
pnpm build
cargo check --manifest-path src-tauri/Cargo.toml
```

Expected: vite 产出 `dist/`；cargo check 无错误（首次编译依赖较久）。

- [ ] **Step 7: Commit**

```bash
git add -A && git commit -m "chore: Tauri 2 (vanilla-ts) 脚手架落地并重命名工程"
```

---

### Task 2: state.rs 基础类型与恢复逻辑（TDD）

**Files:**
- Create: `src-tauri/src/state.rs`
- Modify: `src-tauri/src/lib.rs`（顶部加 `mod state;`）

**Interfaces:**
- Produces: `Config`(Copy+Default)、`Session`、`Phase`、`StatusView`、`StatsView`、`TransitionError(String)`、`Gate::new(config, sessions, now_ms) -> Gate`、`Gate::status(now_ms, typing_active: Option<bool>) -> StatusView`

- [ ] **Step 1: 写失败测试（`src-tauri/src/state.rs` 全文即测试+骨架）**

```rust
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
        Self { writing_minutes: 5, min_chars: 300, release_minutes: 30, idle_timeout_secs: 30 }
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
```

lib.rs 顶部加 `mod state;`。

- [ ] **Step 2: 运行确认失败**

```bash
cargo test --manifest-path src-tauri/Cargo.toml state:: -- --nocapture
```
Expected: 编译失败（`Gate::new` 未实现）。

- [ ] **Step 3: 实现 `Gate::new` 与 `status`（追加到 state.rs）**

```rust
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
            Phase::Released { until_ms } => ("released", (*until_ms - now_ms).max(0) as u64, 0, false),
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
```

（stats 暂返回零值，Task 5 实现。`use chrono::{Local, TimeZone}` 供 Task 5 使用，此前会有 unused warning，可先 `#[allow(unused_imports)]` 或 Task 5 再引入。）

- [ ] **Step 4: 运行确认通过**

```bash
cargo test --manifest-path src-tauri/Cargo.toml state::
```
Expected: `test result: ok. 2 passed`

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat(state): Gate 基础类型与启动恢复（中断写作标记放弃/放行窗口恢复）"
```

---

### Task 3: 状态机转移 start_intake / cancel_intake / begin_writing（TDD）

**Files:**
- Modify: `src-tauri/src/state.rs`

**Interfaces:**
- Consumes: Task 2 的 `Gate`/`Phase`
- Produces: `Gate::start_intake() -> Result<(), TransitionError>`、`Gate::cancel_intake() -> Result<(), TransitionError>`、`Gate::begin_writing(now_ms: i64, concept: &str) -> Result<(), TransitionError>`

- [ ] **Step 1: 追加失败测试（tests 模块内）**

```rust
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
```

- [ ] **Step 2: 运行确认失败**

```bash
cargo test --manifest-path src-tauri/Cargo.toml state::
```
Expected: 编译失败（三个方法未定义）。

- [ ] **Step 3: 实现（追加到 impl Gate）**

```rust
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
```

- [ ] **Step 4: 运行确认通过**

```bash
cargo test --manifest-path src-tauri/Cargo.toml state::
```
Expected: `5 passed`

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat(state): 申请/返回/开始写作转移与概念字数校验"
```

---

### Task 4: heartbeat 打字门控与 complete 放行校验（TDD）

**Files:**
- Modify: `src-tauri/src/state.rs`

**Interfaces:**
- Produces: `Gate::heartbeat(now_ms: i64, typing_active: bool) -> Result<(), TransitionError>`、`Gate::complete(now_ms: i64, essay: &str) -> Result<(), TransitionError>`

- [ ] **Step 1: 追加失败测试**

```rust
    pub(crate) fn to_writing(g: &mut Gate) {
        g.start_intake().unwrap();
        g.begin_writing(now_base(), "浏览器 V8 沙箱逃逸 CVE 的利用链原理").unwrap();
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
```

- [ ] **Step 2: 运行确认失败**

```bash
cargo test --manifest-path src-tauri/Cargo.toml state::
```
Expected: 编译失败（heartbeat/complete 未定义）。

- [ ] **Step 3: 实现（追加到 impl Gate）**

```rust
    pub fn heartbeat(&mut self, now_ms: i64, typing_active: bool) -> Result<(), TransitionError> {
        let Phase::Writing { writing_ms, last_tick_ms } = self.phase else {
            return Err(TransitionError("只有写作状态接受心跳".into()));
        };
        let delta = (now_ms - last_tick_ms).max(0) as u64;
        let acc = if typing_active { writing_ms + delta.min(HEARTBEAT_CAP_MS) } else { writing_ms };
        self.phase = Phase::Writing { writing_ms: acc, last_tick_ms: now_ms };
        Ok(())
    }

    pub fn complete(&mut self, now_ms: i64, essay: &str) -> Result<(), TransitionError> {
        let Phase::Writing { writing_ms, .. } = self.phase else {
            return Err(TransitionError("只有写作状态可以申请放行".into()));
        };
        let target = self.writing_target_ms();
        if writing_ms < target {
            return Err(TransitionError(format!("有效写作时长不足：{} / {} ms", writing_ms, target)));
        }
        let chars = essay.chars().count() as u64;
        if chars < self.config.min_chars {
            return Err(TransitionError(format!("字数不足：{} / {}", chars, self.config.min_chars)));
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
```

- [ ] **Step 4: 运行确认通过**

```bash
cargo test --manifest-path src-tauri/Cargo.toml state::
```
Expected: `9 passed`

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat(state): 打字门控心跳累计（5s 封顶）与放行双重校验"
```

---

### Task 5: abandon / seal_early / settle / stats（TDD）

**Files:**
- Modify: `src-tauri/src/state.rs`

**Interfaces:**
- Produces: `Gate::abandon()`、`Gate::seal_early(now_ms)`、`Gate::settle(now_ms)`、`Gate::stats(now_ms) -> StatsView`（status 内改为调用 stats）

- [ ] **Step 1: 追加失败测试**

```rust
    pub(crate) fn ts_yesterday_local(t: i64) -> i64 {
        let d = Local.timestamp_millis_opt(t).single().unwrap().date_naive().pred_opt().unwrap();
        d.and_hms_opt(12, 0, 0).unwrap().and_local_timezone(Local).single().unwrap().timestamp_millis()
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
        let g = Gate::new(Config::default(), vec![ses("c", Some(ts_yesterday_local(now_base())), None)], now_base());
        let st = g.stats(now_base());
        assert_eq!(st.today_completed, 0);
        assert_eq!(st.streak_days, 1);
    }

    #[test]
    fn status_carries_stats() {
        let g = Gate::new(Config::default(), vec![ses("a", Some(now_base()), None)], now_base());
        assert_eq!(g.status(now_base(), None).stats.today_completed, 1);
    }
```

- [ ] **Step 2: 运行确认失败**

```bash
cargo test --manifest-path src-tauri/Cargo.toml state::
```
Expected: 编译失败（abandon/seal_early/settle/stats 未定义）。

- [ ] **Step 3: 实现（追加到 impl Gate；status 中替换零值 stats）**

```rust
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
        let Some(today) = Local.timestamp_millis_opt(now_ms).single().map(|d| d.date_naive()) else {
            return StatsView { today_completed: 0, streak_days: 0 };
        };
        let mut days: Vec<chrono::NaiveDate> = self
            .sessions
            .iter()
            .filter(|s| s.completed_at.is_some())
            .filter_map(|s| Local.timestamp_millis_opt(s.completed_at.unwrap()).single().map(|d| d.date_naive()))
            .collect();
        days.sort();
        days.dedup();
        let today_completed = days.iter().filter(|&&d| d == today).count() as u64;
        let start = if days.contains(&today) { Some(today) } else { today.pred_opt() };
        let mut streak = 0u64;
        if let Some(mut d) = start {
            while days.contains(&d) {
                streak += 1;
                d = d.pred_opt().unwrap();
            }
        }
        StatsView { today_completed, streak_days: streak }
    }
```

`status` 内将 `stats: StatsView { today_completed: 0, streak_days: 0 }` 改为 `stats: self.stats(now_ms)`。

- [ ] **Step 4: 运行确认通过**

```bash
cargo test --manifest-path src-tauri/Cargo.toml state::
```
Expected: `15 passed`

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat(state): 放弃/提前封闭/惰性结算与今日·连续统计"
```

---

### Task 6: storage.rs JSON 持久化与自愈（TDD）

**Files:**
- Create: `src-tauri/src/storage.rs`
- Modify: `src-tauri/src/lib.rs`（加 `mod storage;`）

**Interfaces:**
- Consumes: Task 2 的 `Config`、`Session`
- Produces: `Store::open(dir: PathBuf) -> (Store, Vec<Session>, Config)`（损坏文件重命名 `.bak` 并回退默认）、`Store::save_sessions(&[Session]) -> io::Result<()>`、`Store::save_config(&Config) -> io::Result<()>`（临时文件+rename 原子写）

- [ ] **Step 1: 写失败测试（storage.rs 全文）**

```rust
use crate::state::{Config, Session};
use serde_json;
use std::fs;
use std::path::{Path, PathBuf};

pub struct Store {
    dir: PathBuf,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp() -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "dfw-test-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().subsec_nanos()
        ));
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn ses(id: &str) -> Session {
        Session {
            id: id.into(),
            concept: "概念".repeat(8),
            essay: String::new(),
            started_at: 1,
            completed_at: Some(2),
            abandoned: false,
            chars: 0,
            writing_ms: 0,
            released_until: None,
        }
    }

    #[test]
    fn roundtrip_sessions_and_config() {
        let dir = tmp();
        let (store, _, _) = Store::open(dir.clone());
        store.save_sessions(&[ses("a")]).unwrap();
        store.save_config(&Config { writing_minutes: 9, ..Default::default() }).unwrap();
        let (_, sessions, config) = Store::open(dir.clone());
        assert_eq!(sessions.len(), 1);
        assert_eq!(sessions[0].id, "a");
        assert_eq!(config.writing_minutes, 9);
    }

    #[test]
    fn corrupt_file_backed_up_and_reset() {
        let dir = tmp();
        fs::write(dir.join("sessions.json"), "{{{ 不是 json").unwrap();
        let (_, sessions, _) = Store::open(dir.clone());
        assert!(sessions.is_empty());
        assert!(dir.join("sessions.json.bak").exists());
    }
}
```

lib.rs 加 `mod storage;`。

- [ ] **Step 2: 运行确认失败**

```bash
cargo test --manifest-path src-tauri/Cargo.toml storage::
```
Expected: 编译失败（`Store` 方法未实现）。

- [ ] **Step 3: 实现（追加到 storage.rs）**

```rust
impl Store {
    pub fn open(dir: PathBuf) -> (Store, Vec<Session>, Config) {
        let _ = fs::create_dir_all(&dir);
        let sessions = Self::load(&dir.join("sessions.json")).unwrap_or_default();
        let config = Self::load(&dir.join("config.json")).unwrap_or_default();
        (Store { dir }, sessions, config)
    }

    fn load<T: serde::de::DeserializeOwned>(path: &Path) -> Option<T> {
        let raw = fs::read_to_string(path).ok()?;
        match serde_json::from_str(&raw) {
            Ok(v) => Some(v),
            Err(_) => {
                let _ = fs::rename(path, path.with_extension("json.bak"));
                None
            }
        }
    }

    pub fn save_sessions(&self, sessions: &[Session]) -> std::io::Result<()> {
        self.save("sessions.json", sessions)
    }

    pub fn save_config(&self, config: &Config) -> std::io::Result<()> {
        self.save("config.json", config)
    }

    fn save<T: serde::Serialize>(&self, name: &str, value: &T) -> std::io::Result<()> {
        let path = self.dir.join(name);
        let tmp = self.dir.join(format!("{}.tmp", name));
        let json = serde_json::to_string_pretty(value)
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
        fs::write(&tmp, json)?;
        fs::rename(&tmp, &path)
    }
}
```

- [ ] **Step 4: 运行确认通过**

```bash
cargo test --manifest-path src-tauri/Cargo.toml storage::
```
Expected: `2 passed`

- [ ] **Step 5: Commit**

```bash
git add -A && git commit -m "feat(storage): appData 目录 JSON 原子持久化与损坏自愈"
```

---

### Task 7: commands.rs 门面与 lib.rs 装配（托盘/关窗隐藏）

**Files:**
- Create: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/lib.rs`（整文件替换为最终装配）

**Interfaces:**
- Consumes: Task 2-6 全部
- Produces: Tauri 命令 `get_status / start_intake / cancel_intake / begin_writing{concept} / heartbeat{typingActive} / complete{essay} / abandon / seal_early / get_config / set_config{config}`，全部返回 `StatusView`（get/set_config 返回 `Config`）；`commands::tray_seal(&AppHandle)`；托盘菜单 显示窗口/提前封闭/退出；关闭窗口=隐藏

- [ ] **Step 1: 写 `src-tauri/src/commands.rs`（薄门面，逻辑已被 Task 2-5 测过）**

```rust
use crate::state::{Config, Gate, StatusView};
use crate::AppState;
use std::sync::atomic::Ordering;
use tauri::State;

pub fn now_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("系统时间早于 1970")
        .as_millis() as i64
}

type CmdResult = Result<StatusView, String>;

fn view(state: &State<AppState>, gate: &mut Gate, now: i64, active: Option<bool>) -> StatusView {
    gate.settle(now);
    let mut v = gate.status(now, active);
    v.save_warning = state.save_warning.load(Ordering::Relaxed);
    v
}

fn persist(state: &State<AppState>, gate: &Gate) {
    let failed = state.store.save_sessions(&gate.sessions).is_err();
    state.save_warning.store(failed, Ordering::Relaxed);
}

#[tauri::command]
pub fn get_status(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn start_intake(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.start_intake().map_err(|e| e.to_string())?;
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn cancel_intake(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.cancel_intake().map_err(|e| e.to_string())?;
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn begin_writing(state: State<AppState>, concept: String) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.begin_writing(now, &concept).map_err(|e| e.to_string())?;
    persist(&state, &gate);
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn heartbeat(state: State<AppState>, typing_active: bool) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.heartbeat(now, typing_active).map_err(|e| e.to_string())?;
    Ok(view(&state, &mut gate, now, Some(typing_active)))
}

#[tauri::command]
pub fn complete(state: State<AppState>, essay: String) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.complete(now, &essay).map_err(|e| e.to_string())?;
    persist(&state, &gate);
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn abandon(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.abandon().map_err(|e| e.to_string())?;
    persist(&state, &gate);
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn seal_early(state: State<AppState>) -> CmdResult {
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    gate.seal_early(now).map_err(|e| e.to_string())?;
    persist(&state, &gate);
    Ok(view(&state, &mut gate, now, None))
}

#[tauri::command]
pub fn get_config(state: State<AppState>) -> Result<Config, String> {
    Ok(state.gate.lock().unwrap().config)
}

#[tauri::command]
pub fn set_config(state: State<AppState>, config: Config) -> Result<Config, String> {
    if config.writing_minutes == 0 || config.min_chars == 0 || config.release_minutes == 0 || config.idle_timeout_secs == 0 {
        return Err("配置项必须全部大于 0".into());
    }
    state.store.save_config(&config).map_err(|e| e.to_string())?;
    state.gate.lock().unwrap().config = config;
    Ok(config)
}

pub fn tray_seal(app: &tauri::AppHandle) {
    let state = app.state::<AppState>();
    let now = now_ms();
    let mut gate = state.gate.lock().unwrap();
    let _ = gate.seal_early(now);
    persist(&state, &gate);
}
```

- [ ] **Step 2: 替换 `src-tauri/src/lib.rs`（最终装配）**

```rust
mod commands;
mod state;
mod storage;

use std::sync::atomic::AtomicBool;
use std::sync::Mutex;
use tauri::{
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
    Manager, WindowEvent,
};

pub struct AppState {
    pub gate: Mutex<state::Gate>,
    pub store: storage::Store,
    pub save_warning: AtomicBool,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let (store, sessions, config) = storage::Store::open(dir);
            let gate = state::Gate::new(config, sessions, commands::now_ms());
            app.manage(AppState {
                gate: Mutex::new(gate),
                store,
                save_warning: AtomicBool::new(false),
            });

            let show = MenuItem::with_id(app, "show", "显示窗口", true, None::<&str>)?;
            let seal = MenuItem::with_id(app, "seal", "提前封闭", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "退出", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &seal, &quit])?;
            TrayIconBuilder::with_id("main-tray")
                .icon(app.default_window_icon().expect("缺少窗口图标").clone())
                .tooltip("多巴胺隔离防火墙")
                .menu(&menu)
                .show_menu_on_left_click(true)
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "seal" => commands::tray_seal(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .build(app)?;
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                let _ = window.hide();
                api.prevent_close();
            }
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_status,
            commands::start_intake,
            commands::cancel_intake,
            commands::begin_writing,
            commands::heartbeat,
            commands::complete,
            commands::abandon,
            commands::seal_early,
            commands::get_config,
            commands::set_config
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 3: 验证**

```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
```
Expected: 全部测试通过（17 passed），无编译错误/warning。

- [ ] **Step 4: Commit**

```bash
git add -A && git commit -m "feat(app): 命令门面 + 托盘常驻 + 关窗隐藏装配"
```

---

### Task 8: 前端四视图 + 心跳循环 + 样式

**Files:**
- Overwrite: `src/main.ts`、`src/styles.css`

**Interfaces:**
- Consumes: Task 7 的命令与 `StatusView` JSON 形状（phase: "sealed"|"intake"|"writing"|"released"）
- Produces: IME 安全的按阶段建骨架/每秒只更新动态文本的 UI；textarea 禁粘贴；写作视图本地字数

- [ ] **Step 1: 写 `src/main.ts`（整文件）**

```ts
import { invoke } from "@tauri-apps/api/core";

interface Config {
  writing_minutes: number;
  min_chars: number;
  release_minutes: number;
  idle_timeout_secs: number;
}
interface StatsView { today_completed: number; streak_days: number; }
interface StatusView {
  phase: "sealed" | "intake" | "writing" | "released";
  remaining_ms: number;
  writing_ms: number;
  paused: boolean;
  min_chars: number;
  concept_min_chars: number;
  config: Config;
  stats: StatsView;
  save_warning: boolean;
}

const app = document.querySelector<HTMLDivElement>("#app")!;
const warnToast = document.createElement("div");
warnToast.id = "warn";
warnToast.hidden = true;
warnToast.textContent = "⚠ 记录保存失败";
document.body.appendChild(warnToast);

let phase: StatusView["phase"] | "" = "";
let concept = "";
let essay = "";
let charsNow = 0;
let lastKeyAt = 0;
let cfg: Config = { writing_minutes: 5, min_chars: 300, release_minutes: 30, idle_timeout_secs: 30 };

function fmt(ms: number): string {
  const s = Math.max(0, Math.ceil(ms / 1000));
  return `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
}

const escapeHtml = (s: string): string =>
  s.replace(/[&<>"']/g, c => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!);

function ref(name: string): HTMLElement {
  return app.querySelector<HTMLElement>(`[data-ref=${name}]`)!;
}

function build(s: StatusView): void {
  cfg = s.config;
  if (s.phase === "sealed") {
    app.innerHTML = `
      <div class="view">
        <div class="badge sealed">⛔ 网络封闭</div>
        <button class="big" data-ref="apply">我有冲动，申请放行</button>
        <div class="stats">今日完成 <b data-ref="today">0</b> 次 · 连续 <b data-ref="streak">0</b> 天</div>
      </div>`;
    (ref("apply") as HTMLButtonElement).onclick = () => act("start_intake");
  } else if (s.phase === "intake") {
    app.innerHTML = `
      <div class="view">
        <label for="concept">今天遇到的一个困难概念（≥ ${s.concept_min_chars} 字）</label>
        <textarea id="concept" data-ref="concept" rows="3" placeholder="例：浏览器 V8 某个 CVE 的利用原理……"></textarea>
        <div class="hint"><span data-ref="conceptCount">0</span> / ${s.concept_min_chars} 字</div>
        <button class="big" data-ref="begin" disabled>开始硬核白描 ${fmt(s.config.writing_minutes * 60000)}</button>
        <button class="ghost" data-ref="back">返回</button>
      </div>`;
    const ta = ref("concept") as HTMLTextAreaElement;
    ta.value = concept;
    const begin = ref("begin") as HTMLButtonElement;
    const update = () => {
      concept = ta.value;
      const n = [...ta.value.trim()].length;
      ref("conceptCount").textContent = String(n);
      begin.disabled = n < s.concept_min_chars;
    };
    ta.oninput = update;
    update();
    ta.focus();
    begin.onclick = () => act("begin_writing", { concept });
    (ref("back") as HTMLButtonElement).onclick = () => act("cancel_intake");
  } else if (s.phase === "writing") {
    app.innerHTML = `
      <div class="view">
        <div class="concept" data-ref="conceptShow">${escapeHtml(concept)}</div>
        <div class="timer" data-ref="timer">${fmt(s.remaining_ms)}</div>
        <div class="paused" data-ref="paused" hidden>⏸ 暂停——继续打字才能推进倒计时</div>
        <textarea data-ref="essay" rows="9" placeholder="硬核白描：把它讲清楚，讲给未来的自己。禁止粘贴。"></textarea>
        <div class="hint"><span data-ref="count">0</span> / ${s.min_chars} 字</div>
        <button class="big" data-ref="complete" disabled>完成，申请放行</button>
        <button class="ghost danger" data-ref="abandon">放弃（本次作废）</button>
      </div>`;
    const ta = ref("essay") as HTMLTextAreaElement;
    ta.value = essay;
    const sync = () => {
      essay = ta.value;
      charsNow = [...ta.value].length;
    };
    sync();
    ta.addEventListener("input", () => { lastKeyAt = Date.now(); sync(); });
    ta.addEventListener("keydown", () => { lastKeyAt = Date.now(); });
    ta.addEventListener("paste", e => e.preventDefault());
    ta.focus();
    (ref("complete") as HTMLButtonElement).onclick = () => act("complete", { essay });
    (ref("abandon") as HTMLButtonElement).onclick = () => act("abandon");
  } else {
    app.innerHTML = `
      <div class="view">
        <div class="badge ok">✅ 已放行</div>
        <div class="timer" data-ref="timer">${fmt(s.remaining_ms)}</div>
        <div class="hint">放行窗口剩余时间，到点自动封闭</div>
        <button class="ghost" data-ref="seal">写完了，提前封闭</button>
      </div>`;
    (ref("seal") as HTMLButtonElement).onclick = () => act("seal_early");
  }
}

function update(s: StatusView): void {
  cfg = s.config;
  if (s.phase === "sealed") {
    ref("today").textContent = String(s.stats.today_completed);
    ref("streak").textContent = String(s.stats.streak_days);
  } else if (s.phase === "writing") {
    ref("timer").textContent = fmt(s.remaining_ms);
    ref("count").textContent = String(charsNow);
    ref("paused").hidden = !s.paused;
    (ref("complete") as HTMLButtonElement).disabled = !(s.remaining_ms === 0 && charsNow >= s.min_chars);
  } else if (s.phase === "released") {
    ref("timer").textContent = fmt(s.remaining_ms);
  }
  warnToast.hidden = !s.save_warning;
}

function apply(s: StatusView): void {
  if (s.phase !== phase) {
    const entering = s.phase;
    if (entering === "intake") concept = "";
    if (entering === "writing") { essay = ""; charsNow = 0; lastKeyAt = Date.now(); }
    phase = entering;
    build(s);
    if (entering === "writing") concept = "";
  }
  update(s);
}

async function act(cmd: string, args?: Record<string, unknown>): Promise<void> {
  try {
    apply(await invoke<StatusView>(cmd, args));
  } catch (e) {
    console.error(e);
    try { apply(await invoke<StatusView>("get_status")); } catch { /* 后端不可达，下个心跳重试 */ }
  }
}

setInterval(() => {
  if (phase === "writing") {
    const active = Date.now() - lastKeyAt <= cfg.idle_timeout_secs * 1000;
    void act("heartbeat", { typingActive: active });
  } else {
    void act("get_status");
  }
}, 1000);

void (async () => {
  try {
    apply(await invoke<StatusView>("get_status"));
  } catch (e) {
    app.innerHTML = `<div class="view"><div class="badge sealed">⛔ 启动失败</div><div class="hint">${escapeHtml(String(e))}</div></div>`;
  }
})();
```

- [ ] **Step 2: 写 `src/styles.css`（整文件）**

```css
:root {
  color-scheme: dark;
  --bg: #0f1115;
  --panel: #171a21;
  --text: #e6e6e6;
  --dim: #8a8f98;
  --accent: #f5a623;
  --danger: #e5484d;
  --ok: #46a758;
}

* { box-sizing: border-box; }

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font: 14px/1.6 "PingFang SC", "Microsoft YaHei", system-ui, sans-serif;
  user-select: none;
}

.view {
  display: flex;
  flex-direction: column;
  gap: 12px;
  padding: 20px;
  height: 100vh;
}

.badge {
  font-size: 20px;
  font-weight: 700;
  text-align: center;
  padding: 14px 0;
  border-radius: 10px;
  background: var(--panel);
}
.badge.sealed { color: var(--danger); }
.badge.ok { color: var(--ok); }

.timer {
  font-size: 44px;
  font-weight: 700;
  text-align: center;
  font-variant-numeric: tabular-nums;
  letter-spacing: 2px;
}

.concept {
  background: var(--panel);
  border-radius: 8px;
  padding: 8px 10px;
  color: var(--dim);
  font-size: 13px;
  max-height: 52px;
  overflow: auto;
  user-select: text;
}

textarea {
  width: 100%;
  resize: none;
  background: var(--panel);
  color: var(--text);
  border: 1px solid #2a2f3a;
  border-radius: 8px;
  padding: 10px;
  font: inherit;
  user-select: text;
}
textarea:focus { outline: 1px solid var(--accent); }

label { color: var(--dim); }

.hint { color: var(--dim); font-size: 12px; text-align: center; }

.paused {
  color: var(--accent);
  font-size: 13px;
  text-align: center;
  background: rgba(245, 166, 35, 0.1);
  border-radius: 6px;
  padding: 4px 0;
}

button {
  border: none;
  border-radius: 8px;
  font: inherit;
  cursor: pointer;
  padding: 10px;
}
button.big {
  background: var(--accent);
  color: #1a1200;
  font-size: 16px;
  font-weight: 700;
  padding: 14px;
}
button.big:disabled { background: #3a3f4a; color: #767c88; cursor: not-allowed; }
button.ghost { background: transparent; color: var(--dim); border: 1px solid #2a2f3a; }
button.ghost.danger { color: var(--danger); }

.stats { text-align: center; color: var(--dim); }
.stats b { color: var(--accent); }

#warn {
  position: fixed;
  bottom: 8px;
  right: 8px;
  background: rgba(229, 72, 77, 0.15);
  color: var(--danger);
  border-radius: 6px;
  padding: 4px 10px;
  font-size: 12px;
}
```

- [ ] **Step 3: 验证前端构建**

```bash
pnpm build
```
Expected: `tsc` 无错误、vite 构建成功产出 `dist/`。

- [ ] **Step 4: Commit**

```bash
git add -A && git commit -m "feat(ui): 四视图状态镜像 UI、打字门控心跳与极简暗色主题"
```

---

### Task 9: 端到端验收与 README

**Files:**
- Create: `README.md`

**Interfaces:**
- Consumes: 全部

- [ ] **Step 1: 全量测试与打包验证**

```bash
cargo test --manifest-path src-tauri/Cargo.toml
pnpm tauri build
```
Expected: 17 个测试全绿；构建产出 `src-tauri/target/release/bundle/macos/Dopamine Firewall.app`（首次 release 编译数分钟属正常）。若 CI/沙箱限制 GUI 构建签名环节，以 `cargo build --release --manifest-path src-tauri/Cargo.toml` 通过为准并如实记录。

- [ ] **Step 2: 写 `README.md`**

````markdown
# Dopamine Firewall · 多巴胺隔离防火墙

> 想刷手机？先把今天遇到的一个困难概念写清楚。5 分钟打字门控白描，换 30 分钟放行窗口。

一款逆向工具：别人增加连接，它切断冲动。基于 Tauri 2 的置顶桌面小组件，兼容 macOS 与 Windows。

## 工作原理

```
SEALED 封闭 ─我有冲动→ INTAKE 输入困难概念(≥10字) ─→ WRITING 硬核白描
   ↑                                                    │ 打字才计时(停手30s暂停, 单次累计封顶5s)
   ↑←──────── 放弃(作废) ────────────────────────────────┤
   ↑                                                    ↓ 时长≥5min 且 ≥300字(Rust复核)
   ↑←── 到点自动封闭/提前封闭 ←── RELEASED 已放行(30min) ←─┘
```

- 荣誉门闩：不修改系统防火墙，无需任何权限
- 放行校验全部在 Rust 侧：有效写作时长、字数双重复核，禁粘贴
- 会话（概念 + 白描全文）持久化在本地 appData，附今日完成数与连续天数

## 开发

```bash
pnpm install
pnpm tauri dev      # 开发
cargo test --manifest-path src-tauri/Cargo.toml   # 核心状态机单测
```

## 构建

```bash
pnpm tauri build    # macOS 产出 .app/.dmg；Windows 产出 .msi/.exe
```

Windows 构建在 Windows 机器（或 GitHub Actions matrix）执行同一命令即可，无需改代码。

## 配置

`appDataDir/config.json`（macOS: `~/Library/Application Support/com.dopamine-firewall.desktop/`，Windows: `%APPDATA%\com.dopamine-firewall.desktop\`）：

```json
{ "writing_minutes": 5, "min_chars": 300, "release_minutes": 30, "idle_timeout_secs": 30 }
```

## 路线图

- [ ] 真实防火墙插件（macOS pf / Windows netsh，可选开启）
- [ ] 白描笔记导出与 streak 热力图
- [ ] 放行时段域名白名单

## License

MIT
````

- [ ] **Step 3: 冒烟建议（可选，需 GUI）**

`pnpm tauri dev` 手动走一遍：申请放行 → 输入概念 → 停手 30s 观察暂停 → 持续打字至倒计时归零且 ≥300 字 → 放行 30 分钟 → 提前封闭。

- [ ] **Step 4: Commit**

```bash
git add -A && git commit -m "docs: README（原理/开发/构建/配置/路线图）"
```

---

## Self-Review 结论

- **Spec 覆盖**：§3 窗口/托盘 → Task 1/7；§4 状态机+门控+异常恢复 → Task 2-5；§5 架构/命令/数据 → Task 6-7；§6 错误处理（save_warning、损坏自愈、非法转移回落 get_status）→ Task 6/7/8；§7 测试 → 各任务 TDD + Task 9；§8 跨平台 → 全程仅跨平台 API + Task 9 README。无遗漏。
- **占位符**：无 TBD/TODO；所有步骤含完整代码与命令。
- **类型一致性**：`StatusView`（去 chars 字段）、`heartbeat(typing_active)`、`cancel_intake` 已与 spec 修正稿对齐；JS camelCase（`typingActive`）↔ Rust snake_case 映射已标注。
