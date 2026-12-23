// หน้าเล่น และกล่องตั้งค่า
import { type Game, MAP, sleep } from "./kit";
import type { Suite } from "./run";

const HASH = `#/play/${MAP}`;
const numbers = (g: Game, css: string) => (g.one(css).getAttribute("aria-label")?.match(/\d+/g) ?? []).map(Number);
const hearts = (g: Game) => numbers(g, ".hearts")[0];
const presses = (g: Game) => numbers(g, ".cubes")[0];
const store = (g: Game, key: string) => JSON.parse(g.win.localStorage.getItem(`penguin-slide-${key}`) ?? "null");
/** ไถลแล้วรอจนนับครั้งขึ้นและเพนกวินหยุด */
async function slide(g: Game, code: string) {
  const from = presses(g) ?? 0;
  g.key(code);
  await g.until(`นับครั้งหลังกด ${code}`, () => g.has(".result") || presses(g) === from + 1, 3000);
  await sleep(800);
}
const restart = async (g: Game) => {
  g.key("KeyR");
  await g.until("เริ่มใหม่", () => presses(g) === 0 && !g.has(".result"), 3000);
  await sleep(250);
};
const PATH = ["KeyD", "ArrowUp", "KeyA", "KeyW", "ArrowRight"];
const mapCode = (g: Game) => g.one(".ticket output").textContent;

export const play: Suite = {
  name: "หน้าเล่น",
  hash: HASH,
  sizes: [1, 3],
  ready: (g) => g.ready(),
  steps: {
    "เปิดตามรหัส หัวใจเต็ม ยังไม่ได้กด": (g) => mapCode(g) === MAP && hearts(g) === 3 && presses(g) === 0,
    ปุ่มย้อนกับเริ่มใหม่ยังกดไม่ได้: (g) =>
      g.all(".tools button").filter((b) => b.getAttribute("aria-disabled") === "true").length === 2,
    กดทิศที่ติดแล้วไม่นับ: async (g) => {
      g.key("KeyS");
      await sleep(400);
      return presses(g) === 0;
    },
    ผ่านหนามแล้วหัวใจลดหนึ่งดวง: async (g) => {
      await slide(g, "KeyD");
      await slide(g, "KeyW");
      const before = hearts(g);
      await slide(g, "KeyD");
      return before === 3 && hearts(g) === 2;
    },
    ย้อนแล้วหัวใจกลับมา: async (g) => {
      await g.tap(".tools button:nth-child(1)");
      await sleep(300);
      return hearts(g) === 3;
    },
    "ตกหลุมแล้วขึ้นแผ่นสรุป ย้อนแล้วเล่นต่อได้": async (g) => {
      await restart(g);
      await slide(g, "KeyW");
      await g.until("แผ่นตกหลุม", () => g.has(".result"), 3000);
      await g.still();
      const covered = [...g.misfits(), ...g.overlaps()];
      const lost = !g.has(".digits");
      await g.tap(".result .row button");
      await sleep(300);
      return covered.length ? covered : lost && !g.has(".result") && hearts(g) === 3;
    },
    ใบ้แล้วบอกทิศ: async (g) => {
      await restart(g);
      await g.tap(".tools button:nth-child(3)");
      return /\d/.test(g.one(".say").textContent ?? "");
    },
    "เดินตามเฉลยได้ 100 คะแนน": async (g) => {
      await restart(g);
      for (const k of PATH) await slide(g, k);
      await g.until("แผ่นชนะ", () => g.has(".digits"), 3000);
      await g.still();
      const covered = [...g.misfits(), ...g.overlaps()];
      return covered.length ? covered : numbers(g, ".digits")[0] === 100;
    },
    กดเริ่มใหม่จากแผ่นสรุป: async (g) => {
      await g.tap(".result .row button:nth-child(2)");
      await sleep(300);
      return !g.has(".result") && presses(g) === 0;
    },
    ลากนิ้วบนกระดานแล้วไถล: async (g) => {
      await g.swipe(90, 8);
      await sleep(900);
      return presses(g) === 1;
    },
    ปุ่มทิศบนจอใช้ได้: async (g) => {
      await restart(g);
      const pad = g.all(".pad button");
      // จอแนวนอนใช้แป้นพิมพ์หรือลากนิ้ว ปุ่มทิศซ่อนไว้
      if (!pad[3]?.checkVisibility()) return g.size.w > g.size.h;
      await g.tap(pad[3]);
      await sleep(900);
      return presses(g) === 1;
    },
    เก็บแมพแล้วเอาออกได้: async (g) => {
      const mark = ".ticket button:last-child";
      await g.tap(mark);
      const kept = store(g, "maps")?.[0]?.code === MAP && g.one(mark).getAttribute("aria-pressed") === "true";
      await g.tap(mark);
      return kept && store(g, "maps").length === 0;
    },
    "เปลี่ยนระดับแล้วได้แมพระดับนั้น ที่อยู่เว็บเปลี่ยนตาม": async (g) => {
      await g.tap(".levels button:nth-child(2)");
      await g.until("แมพใหม่", () => mapCode(g) !== MAP);
      await sleep(100);
      return (
        g.one(".levels button:nth-child(2)").getAttribute("aria-pressed") === "true" &&
        g.win.location.hash === `#/play/${mapCode(g)}`
      );
    },
    กดสุ่มแล้วได้แมพใหม่ระดับเดิม: async (g) => {
      const old = mapCode(g);
      g.key("KeyN");
      await g.until("แมพใหม่", () => mapCode(g) !== old);
      return g.one(".levels button:nth-child(2)").getAttribute("aria-pressed") === "true";
    },
  },
};

const gear = ".nav button:first-child";
const box = ".settings";
export const settings: Suite = {
  name: "กล่องตั้งค่า",
  hash: HASH,
  sizes: [0, 1, 2, 3, 4, 5],
  ready: (g) => g.ready(),
  steps: {
    "กางแล้วอยู่ในจอครบทุกด้าน ข้างในไม่ทับกัน": async (g) => {
      await g.tap(gear);
      await g.still();
      const r = g.one(box).getBoundingClientRect();
      const out = r.left < 0 || r.top < 0 || r.right > g.size.w || r.bottom > g.size.h;
      return [...(out ? [`ล้นจอ ${[r.left, r.top, r.right, r.bottom].map(Math.round)}`] : []), ...g.overlaps()];
    },
    กดปุ่มในกล่องได้ทุกปุ่ม: async (g) => {
      const snow = `${box} button`;
      const was = g.one(snow).getAttribute("aria-pressed");
      await g.tap(snow);
      const now = g.one(snow).getAttribute("aria-pressed");
      await g.tap(snow);
      return was === "true" && now === "false";
    },
    เลื่อนความดังแล้วจำไว้: async (g) => {
      await g.fill("#vol-music", "40");
      await g.fill("#vol-effects", "25");
      const v = store(g, "sound");
      return v.music === 0.4 && v.effects === 0.25;
    },
    "กด M ปิดเสียง กดอีกทีได้ค่าเดิม": async (g) => {
      const shown = () => g.all(`${box} b`).map((b) => b.textContent);
      g.key("KeyM");
      await sleep(80);
      const mute = shown().every((t) => !/\d/.test(t ?? ""));
      g.key("KeyM");
      await sleep(80);
      return mute && shown().join() === "40,25";
    },
    "กด Esc แล้วปิด": async (g) => {
      g.key("Escape");
      await sleep(80);
      return !g.has(box);
    },
    กดข้างนอกแล้วปิด: async (g) => {
      await g.tap(gear);
      const open = g.has(box);
      await g.tapOutside(box);
      return open && !g.has(box);
    },
  },
};
