# Dopamine Firewall · 多巴胺隔离防火墙

[![ci](https://github.com/hi-unc1e/dopamine-firewall/actions/workflows/ci.yml/badge.svg)](https://github.com/hi-unc1e/dopamine-firewall/actions/workflows/ci.yml)
[![release](https://github.com/hi-unc1e/dopamine-firewall/actions/workflows/release.yml/badge.svg)](https://github.com/hi-unc1e/dopamine-firewall/actions/workflows/release.yml)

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

- **荣誉门闩**：不修改系统防火墙，无需任何权限
- 放行校验全部在 Rust 侧：有效写作时长、字数双重复核，写作区禁粘贴
- 会话（概念 + 白描全文）持久化在本地 appData，附今日完成数与连续天数
- 托盘常驻，关窗即隐藏；置顶小窗随时可见当前状态

## 开发

```bash
pnpm install
pnpm tauri dev                                   # 开发运行
cargo test --manifest-path src-tauri/Cargo.toml  # 核心状态机单测（17 个）
```

## 构建

```bash
pnpm tauri build   # macOS 产出 .app/.dmg；Windows 产出 .msi/.exe
```

Windows 构建在 Windows 机器（或 GitHub Actions matrix）执行同一命令即可，无需改代码。

## 配置

`appDataDir/config.json`（macOS：`~/Library/Application Support/com.dopamine-firewall.desktop/`，Windows：`%APPDATA%\com.dopamine-firewall.desktop\`）：

```json
{ "writing_minutes": 5, "min_chars": 300, "release_minutes": 30, "idle_timeout_secs": 30 }
```

## 路线图

- [ ] 真实防火墙插件（macOS pf / Windows netsh，可选开启）
- [ ] 白描笔记导出与 streak 热力图
- [ ] 放行时段域名白名单

## License

MIT
