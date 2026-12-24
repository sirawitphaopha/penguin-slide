// รันตัวตรวจหน้าจอทุกชุด แล้วรายงานบนหน้านี้ · ?only=lab,sweep เลือกบางชุด · ?size=1 เลือกขนาดจอเดียว
import { hands, hurt, keep, picture, queue } from "./hands";
import { Game, SIZES, sleep } from "./kit";
import { lab } from "./lab";
import { lang } from "./lang";
import { bad, badLab, junk, loose } from "./links";
import { broken, maps } from "./maps";
import { play, settings } from "./play";
import { sound } from "./sound";
import { sweep } from "./sweep";
import { units } from "./units";

/** ผ่านคืน true ไม่ผ่านคืน false หรือรายการของที่ผิด */
type Verdict = boolean | string[];
export type Suite = {
  name: string;
  hash: string;
  sizes: number[];
  ready: (g: Game) => Promise<void>;
  before?: () => void;
  lang?: "th" | "en";
  steps: Record<string, (g: Game) => Verdict | Promise<Verdict>>;
};

const SUITES: Record<string, Suite> = {
  units,
  play,
  settings,
  maps,
  lab,
  broken,
  hands,
  hurt,
  queue,
  keep,
  picture,
  sound,
  ...bad,
  "link-loose": loose,
  "link-lab": badLab,
  junk,
  lang,
  "play-en": { ...play, name: "หน้าเล่นภาษาอังกฤษ", lang: "en", sizes: [3, 5] },
  ...sweep,
};
const params = new URLSearchParams(location.search);
const only = params.get("only")?.split(",");
const size = params.get("size");
const chosen = Object.entries(SUITES).filter(([id]) => !only || only.some((o) => id.startsWith(o)));
const count = (list: [string, Suite][]) =>
  list.reduce((n, [, s]) => n + Object.keys(s.steps).length * s.sizes.length, 0);
const total = count(Object.entries(SUITES));

export type Result = { suite: string; size: string; step: string; ok: boolean; note: string };
const results: Result[] = [];
const list = document.querySelector("#list") as HTMLElement;
const sum = document.querySelector("#sum") as HTMLElement;
function row(text: string, kind: string, note = "") {
  const li = document.createElement("li");
  li.className = kind;
  li.textContent = text;
  if (note) li.append(Object.assign(document.createElement("small"), { textContent: note }));
  list.append(li);
  li.scrollIntoView({ block: "end" });
}
function tally(end = "") {
  const bad = results.filter((r) => !r.ok).length;
  sum.textContent = `ทั้งหมด ${total} ข้อ\nทำไปแล้ว ${results.length} ข้อ ผ่าน ${results.length - bad} ตก ${bad}\nเหลือ ${total - results.length} ข้อ${end}`;
}
function record(r: Result) {
  results.push(r);
  row(`${r.ok ? "✅" : "❌"} ${r.step}`, r.ok ? "good" : "bad", r.note);
  tally();
}

/** สลับไปแท็บอื่นแล้วโครมหยุดภาพเคลื่อนไหวของแท็บนี้ ผลช่วงนั้นเชื่อไม่ได้ */
let slept = document.hidden;
document.addEventListener("visibilitychange", () => {
  if (document.hidden) slept = true;
});
async function awake() {
  if (document.hidden) sum.textContent += "\nหยุดรอ เปิดแท็บนี้ให้เห็นบนจอแล้วจะตรวจต่อเอง";
  while (document.hidden) await sleep(500);
  slept = false;
}
/** ตรวจหนึ่งชุด แท็บถูกซ่อนระหว่างนั้นเมื่อไหร่ ทิ้งผลแล้วตรวจชุดนั้นใหม่ */
async function runAwake(suite: Suite, at: number) {
  const [kept, rows] = [results.length, list.children.length];
  for (;;) {
    await awake();
    await runSuite(suite, at);
    if (!slept) return;
    results.length = kept;
    while (list.children.length > rows) list.lastElementChild?.remove();
  }
}

async function runSuite(suite: Suite, at: number) {
  const size = SIZES[at];
  if (!size) return;
  row(`${suite.name} ${size.name}`, "group");
  localStorage.clear();
  // ตรวจเงียบ ๆ ไม่ต้องมีเพลงซ้อนกัน
  localStorage.setItem("penguin-slide-sound", JSON.stringify({ music: 0, effects: 0 }));
  localStorage.setItem("penguin-slide-lang", suite.lang ?? "th");
  suite.before?.();
  const game = await Game.open(size, suite.hash);
  let alive = true;
  try {
    await suite.ready(game);
  } catch (e) {
    alive = false;
    game.errors.push(String(e));
  }
  for (const [step, test] of Object.entries(suite.steps)) {
    let verdict: Verdict = false;
    let note = alive ? "" : "หน้านี้เปิดไม่ขึ้น";
    if (alive) {
      try {
        verdict = await test(game);
      } catch (e) {
        note = e instanceof Error ? e.message : String(e);
      }
    }
    if (Array.isArray(verdict)) note = `${verdict.length} จุด ${verdict.slice(0, 5).join(" · ")}`;
    const ok = verdict === true || (Array.isArray(verdict) && verdict.length === 0);
    const crash = game.errors.splice(0).join(" · ");
    record({
      suite: suite.name,
      size: size.name,
      step,
      ok: ok && !crash,
      note: [ok ? "" : note, crash].filter(Boolean).join(" · "),
    });
  }
}

const report = { done: false, total, results };
Object.assign(window, { __check: report });
const began = performance.now();
for (const [, suite] of chosen)
  for (const at of suite.sizes) if (size === null || at === Number(size)) await runAwake(suite, at);
localStorage.clear();
report.done = true;
tally(`\nใช้เวลา ${Math.round((performance.now() - began) / 1000)} วินาที`);
