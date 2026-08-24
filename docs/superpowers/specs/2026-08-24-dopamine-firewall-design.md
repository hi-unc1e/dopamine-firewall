# Dopamine Firewall（多巴胺隔离防火墙）设计文档

- 日期：2026-08-24
- 状态：已定稿（自主模式下按推荐项默认，用户可随时推翻）
- 形态：Tauri 2 桌面小组件，兼容 Windows 与 macOS

## 1. 问题与目标

用户每天高频产生"想刷手机、想看反馈"的冲动。本工具用一道**仪式摩擦门**对冲信息流成瘾：产生冲动时，必须先输入"今天遇到的一个困难概念"，并完成 5 分钟打字门控的"硬核白描"写作，之后才进入限时"放行"窗口。用"敲代码上瘾"对冲"信息流上瘾"，同时沉淀一份每日硬核概念笔记。

**成功标准**：
- 冲动 → 完成仪式 → 放行，全流程无需文档即可上手；
- 挂机无效：不持续打字，倒计时不推进；
- Windows 与 macOS 行为一致，均无需管理员权限；
- 核心门控逻辑有 Rust 单测覆盖。

## 2. 方案对比（已选定：荣誉门闩）

| 方案 | 说明 | 结论 |
|------|------|------|
| A. 荣誉门闩 | 应用是置顶"仪式门"：封闭/放行两种状态 + 倒计时。不修改系统网络配置 | **选定**。无权限风险、跨平台一致、MVP 25 分钟黄金时间可完成 |
| B. 真实防火墙集成 | macOS 用 pf、Windows 用 netsh advfirewall 真正断网/恢复 | 否决。需管理员权限；断网后若进程崩溃可能让电脑失联；两平台行为难对齐 |
| C. 混合（门闩 + 预留插件接口） | MVP 做门闩，另写 firewall trait | 否决。YAGNI——本期不写投机接口；保持模块边界清晰即可，未来加拦截插件时再引入 |

前端栈：Vite + 原生 TypeScript（零框架，最轻量，契合 Tauri 哲学与"极简组件"定位）。Svelte/Vue 备选被否决：本 UI 只有一个状态机 + 两三个视图，框架收益低于成本。

## 3. 产品形态

- 420×560 不可缩放小窗，**始终置顶**（alwaysOnTop），标题"多巴胺隔离防火墙"。
- 关闭窗口 = 隐藏（托盘常驻）；托盘菜单：显示窗口 / 提前封闭 / 退出。
- UI 语言：中文优先。

## 4. 核心状态机（权威逻辑在 Rust 侧）

```
SEALED(封闭) ──"我有冲动"──▶ INTAKE(输入概念) ──概念≥10字──▶ WRITING(硬核白描)
   ▲                                                            │
   │◀────────────── 放弃（会话记为 abandoned）──────────────────┤
   ▲                                                            │
   │◀── 放行倒计时结束 / 提前封闭 ── RELEASED(已放行) ◀──完成校验通过──┘
```

### 4.1 状态定义与规则

| 状态 | 进入条件 | UI 呈现 |
|------|----------|---------|
| SEALED | 启动默认态；放行倒计时结束；提前封闭；放弃写作 | "⛔ 网络封闭" + 「我有冲动，申请放行」大按钮 + 统计（今日完成次数 / 连续天数） |
| INTAKE | 点击申请按钮 | 单行输入"今天遇到的一个困难概念"，≥10 字才亮起「开始硬核白描」（前端提示 + Rust `begin_writing` 复核双重校验）；「返回」= cancel_intake 回 SEALED |
| WRITING | INTAKE 提交 | 5:00 门控倒计时 + 多行白描文本域 + 字数进度；禁止粘贴；「放弃」常驻 |
| RELEASED | complete() 校验通过 | "✅ 已放行" + 放行剩余时间倒计时 + 「写完了，提前封闭」 |

### 4.2 打字门控（防挂机核心）

- 前端每秒上报 `heartbeat(typing_active)`：`typing_active` = 距最近一次按键 ≤ 闲置阈值（心跳间隔的累计增量设 5 秒封顶，防止休眠/卡顿一次性刷时长）。
- Rust 侧仅当 `typing_active` 时累计有效写作毫秒数 `writing_ms`；停手超过阈值即暂停，UI 显示"⏸ 暂停——继续打字才能推进倒计时"。
- `complete()` 放行条件（Rust 复核，不信任前端）：
  1. `writing_ms ≥ writing_minutes × 60_000`；
  2. 白描全文按 Unicode 字符数计 ≥ `min_chars`（默认 300）。
- 白描文本域禁用粘贴（paste 事件 preventDefault），强迫"白描"而非搬运。

### 4.3 会话生命周期异常

- 应用在 WRITING 中途被杀/崩溃：启动加载 sessions.json 时，凡有 `started_at` 无 `completed_at` 的会话一律标记 `abandoned`，回到 SEALED。
- 应用在 RELEASED 期间重启：若 `now < released_until` 则恢复 RELEASED 并继续倒计时，否则落 SEALED。
- 放行倒计时结束的转移由 `get_status` / `heartbeat` 惰性结算（发现到期即转 SEALED 并落盘）。

## 5. 架构

```
Dopamine_Firewall/
├── src/                      # 前端（薄镜像）
│   ├── main.ts               # 视图渲染 + 事件绑定 + heartbeat 循环
│   └── styles.css            # 极简暗色主题
├── src-tauri/
│   ├── src/
│   │   ├── lib.rs            # 应用装配：窗口、托盘、命令注册
│   │   ├── state.rs          # 纯状态机：转移 + 校验规则（单测重点）
│   │   ├── commands.rs       # #[tauri::command] 门面，薄
│   │   └── storage.rs        # JSON 持久化，原子写 + 损坏自愈
│   └── tauri.conf.json       # 窗口/托盘/标识符配置
└── docs/superpowers/specs/   # 本文档
```

依赖边界：`commands.rs` 只做参数搬运与装配；全部规则在 `state.rs`（纯函数、可单测）；`storage.rs` 不依赖 Tauri 类型（用 `path` 注入目录，便于测试）。

### 5.1 Tauri 命令接口

| 命令 | 入参 | 出参/行为 |
|------|------|-----------|
| `get_status` | — | 当前状态 + 各倒计时剩余 + 统计快照 |
| `start_intake` | — | SEALED → INTAKE |
| `cancel_intake` | — | INTAKE → SEALED（返回按钮） |
| `begin_writing(concept)` | 概念文本（≥10 字） | INTAKE → WRITING，创建会话记录 |
| `heartbeat(typing_active)` | 是否在打字 | 累计 writing_ms，返回剩余毫秒与暂停标志（字数仅前端本地展示，后端在 complete 时复核） |
| `complete(essay)` | 白描全文 | 校验 §4.2；通过则 WRITING → RELEASED 并落盘 |
| `abandon()` | — | WRITING → SEALED，记 abandoned |
| `seal_early()` | — | RELEASED → SEALED |
| `get_config` / `set_config` | — | 读写 config.json |

（白描全文仅在 `complete` 提交；心跳只上报活跃标志，不传正文。）

### 5.2 数据

- 目录：Tauri `appDataDir`（macOS：`~/Library/Application Support/com.dopamine-firewall.desktop/`；Windows：%APPDATA%）。
- `config.json`：`{ writing_minutes: 5, min_chars: 300, release_minutes: 30, idle_timeout_secs: 30 }`，改动需重启或调 set_config；本期无设置界面。
- `sessions.json`（追加式数组）：
  `{ id, concept, essay, started_at, completed_at?, abandoned, chars, writing_ms, released_until? }`
- 统计从日志推导：今日完成次数（按本地日聚合）、连续天数 streak（截至今天存在完成会话的连续天数）。
- 原子写：先写临时文件再 rename；启动读到损坏 JSON 时重命名为 `*.bak` 并重建空库。

## 6. 错误处理

- 落盘失败：不阻断流程，内存态继续，UI 角标提示"记录保存失败"；
- JSON 损坏：自动备份重置（见 §5.2）；
- 状态机非法转移（如 SEALED 下调 complete）：Rust 返回错误，前端弹回 get_status 同步的真实态。

## 7. 测试

- `state.rs`：全转移矩阵（合法/非法）、打字门控累计、complete 校验边界（差 1 毫秒 / 差 1 字）；
- `storage.rs`：读写往返、损坏自愈、原子性（临时文件存在时逻辑）；
- 前端：薄镜像不写自动化测试，`pnpm tauri dev` 手动验收 §4 流程；
- 验收命令：`cargo test`（src-tauri 内）+ `pnpm tauri build`（macOS 本机验证，产物 .app/.dmg）。

## 8. 跨平台

- 全部能力（托盘、置顶、隐藏到托盘、appDataDir）均为 Tauri 2 跨平台 API；
- 本期在 macOS 开发并验证构建；Windows 构建后续经 GitHub Actions matrix（`pnpm tauri build`）补齐，README 记录步骤；
- Linux 托盘（libappindicator 依赖）不在目标内。

## 9. 非目标（本期不做）

真实防火墙拦截、设置界面、开机自启、多语言、云同步、移动端、白描内容的 AI 评分。

## 10. 未来扩展（仅记录，不承诺）

- `firewall` 插件化：真实断网拦截（pf / netsh），管理员模式可选开启；
- 白描笔记导出（Markdown 汇总）与 streak 热力图；
- 放行时段默认只允许白名单域名（需真实拦截能力，依赖上一条）。
