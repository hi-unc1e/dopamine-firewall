import { invoke } from "@tauri-apps/api/core";

interface Config {
  writing_minutes: number;
  min_chars: number;
  release_minutes: number;
  idle_timeout_secs: number;
}
interface StatsView {
  today_completed: number;
  streak_days: number;
}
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
let cfg: Config = {
  writing_minutes: 5,
  min_chars: 300,
  release_minutes: 30,
  idle_timeout_secs: 30,
};

function fmt(ms: number): string {
  const s = Math.max(0, Math.ceil(ms / 1000));
  return `${String(Math.floor(s / 60)).padStart(2, "0")}:${String(s % 60).padStart(2, "0")}`;
}

const escapeHtml = (s: string): string =>
  s.replace(
    /[&<>"']/g,
    (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[c]!,
  );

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
    ta.addEventListener("input", () => {
      lastKeyAt = Date.now();
      sync();
    });
    ta.addEventListener("keydown", () => {
      lastKeyAt = Date.now();
    });
    ta.addEventListener("paste", (e) => e.preventDefault());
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
    (ref("complete") as HTMLButtonElement).disabled = !(
      s.remaining_ms === 0 &&
      charsNow >= s.min_chars
    );
  } else if (s.phase === "released") {
    ref("timer").textContent = fmt(s.remaining_ms);
  }
  warnToast.hidden = !s.save_warning;
}

function apply(s: StatusView): void {
  if (s.phase !== phase) {
    const entering = s.phase;
    if (entering === "intake") concept = "";
    if (entering === "writing") {
      essay = "";
      charsNow = 0;
      lastKeyAt = Date.now();
    }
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
    try {
      apply(await invoke<StatusView>("get_status"));
    } catch {
      /* 后端暂不可达，等待下个心跳重试 */
    }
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
