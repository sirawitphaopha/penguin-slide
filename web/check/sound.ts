// เสียงประกอบ ใช้เครื่องเสียงจำลองของเบราว์เซอร์ กฎเหมือนของจริงทุกข้อแต่ไม่ดังออกลำโพง และอัดออกมาวัดได้
import { type Game, MAP, sleep } from "./kit";
import type { Suite } from "./run";

type State = { state: string; ready: number; heard: string[] };
type Win = Game["win"] & { __sound: () => State; __ear?: OfflineAudioContext };
const win = (g: Game) => g.win as Win;
const state = (g: Game) => win(g).__sound();
/** 24 ชนิดรวมทุกแบบ 68 เสียง กับเพลงและลม */
const ALL = 70;

function plugEar(g: Game) {
  const w = win(g);
  class Ear extends w.OfflineAudioContext {
    constructor() {
      super(2, 44_100 * 6, 44_100);
      w.__ear = this;
    }
    override get state() {
      return "running" as const;
    }
    override resume = () => Promise.resolve();
    override suspend = () => Promise.resolve();
  }
  w.AudioContext = Ear as unknown as typeof AudioContext;
}
/** ทำอย่างหนึ่งแล้วดูว่าได้ยินเสียงอะไรเพิ่ม */
async function hear(g: Game, act: () => unknown, wait = 80): Promise<string[]> {
  const from = state(g).heard.length;
  await act();
  await sleep(wait);
  return state(g).heard.slice(from);
}
async function wants(g: Game, names: string[], act: () => unknown, wait?: number) {
  const got = await hear(g, act, wait);
  const lost = names.filter((n) => !got.includes(n));
  return lost.length ? [`ไม่ได้ยิน ${lost} ได้ยินแค่ ${got}`] : true;
}
const again = async (g: Game) => {
  g.key("KeyR");
  await sleep(300);
};

export const sound: Suite = {
  name: "เสียงประกอบ",
  hash: `#/play/${MAP}`,
  sizes: [1],
  before: () => localStorage.setItem("penguin-slide-sound", JSON.stringify({ music: 0.5, effects: 1 })),
  ready: (g) => g.ready(),
  steps: {
    กดครั้งแรกแล้วเตรียมเสียงครบทุกเสียง: async (g) => {
      plugEar(g);
      const quiet = state(g).state === "none";
      g.key("ShiftLeft");
      await g.until("เสียงครบ", () => state(g).ready >= ALL, 25_000);
      return quiet && state(g).ready === ALL && state(g).state === "running";
    },
    ไถลแล้วชน: (g) => wants(g, ["slide", "thud"], () => g.key("KeyD"), 900),
    กดทิศที่ติด: async (g) => {
      await again(g);
      return wants(g, ["stuck"], () => g.key("KeyS"), 400);
    },
    ผ่านหนาม: async (g) => {
      for (const k of ["KeyD", "KeyW"]) {
        g.key(k);
        await sleep(900);
      }
      return wants(g, ["slide", "sting"], () => g.key("KeyD"), 900);
    },
    "ย้อน ใบ้ และเริ่มใหม่": async (g) => {
      const undo = await wants(g, ["undo"], () => g.key("KeyZ"));
      const hint = await wants(g, ["hint"], () => g.key("KeyH"));
      const restart = await wants(g, ["undo"], () => g.key("KeyR"));
      return undo === true && hint === true && restart === true;
    },
    ตกหลุมได้ยินน้ำไม่ใช่เสียงชน: async (g) => {
      await sleep(300);
      const got = await hear(g, () => g.key("KeyW"), 1200);
      return got.includes("splash") && !got.includes("thud") ? true : [got.join()];
    },
    "ได้ปลา ก้อนคะแนนชนสามครั้ง": async (g) => {
      await again(g);
      const got = await hear(
        g,
        async () => {
          for (const k of ["KeyD", "KeyW", "KeyA", "KeyW", "KeyD"]) {
            g.key(k);
            await sleep(900);
          }
        },
        500,
      );
      return got.includes("win") && got.filter((n) => n === "clack").length === 3 ? true : [got.join()];
    },
    หัวใจหมด: async (g) => {
      await g.go("#/play/0000-0012");
      await g.until("แมพ", () => g.one(".ticket output").textContent === "0000-0012");
      const got = await hear(
        g,
        async () => {
          for (const k of ["KeyA", "KeyW", "KeyD", "KeyA", "KeyD"]) {
            g.key(k);
            await sleep(900);
          }
          await g.until("แผ่นหัวใจหมด", () => g.has(".result"), 3000);
        },
        300,
      );
      return got.includes("faint") ? true : [got.join()];
    },
    "แมพใหม่ เก็บ นำออก": async (g) => {
      const deal = await wants(g, ["deal"], () => g.key("KeyN"), 500);
      const mark = ".ticket button:last-child";
      const keep = await wants(g, ["stamp"], () => g.tap(mark));
      const drop = await wants(g, ["tear"], () => g.tap(mark));
      return deal === true && keep === true && drop === true ? true : [String([deal, keep, drop])];
    },
    "ปุ่มทั่วไป ปุ่มที่กดไม่ได้ และชี้ปุ่ม": async (g) => {
      const press = await wants(g, ["press"], () => g.tap(".lang"));
      const wrong = await wants(g, ["wrong"], () => g.tap(".tools button:first-child"));
      const over = new g.win.PointerEvent("pointerover", { bubbles: true, pointerType: "mouse" });
      const hover = await wants(g, ["hover"], () => g.one(".levels button").dispatchEvent(over));
      const touch = new g.win.PointerEvent("pointerover", { bubbles: true, pointerType: "touch" });
      const finger = await hear(g, () => g.one(".levels button").dispatchEvent(touch));
      return press === true && wrong === true && hover === true && !finger.length
        ? true
        : [String([press, wrong, hover, finger])];
    },
    "แผ่นหน้าไถล และขั้นตอนในหน้าเบื้องหลัง": async (g) =>
      wants(g, ["sheet", "rock", "danger", "ping"], () => g.go("#/lab/01TP-2R0C"), 9000),
    อัดเสียงออกมาแล้วดังจริงทั้งสองหู: async (g) => {
      const ear = win(g).__ear;
      if (!ear) return false;
      const tape = await ear.startRendering();
      const peak = [0, 1].map((c) => tape.getChannelData(c).reduce((m, v) => Math.max(m, Math.abs(v)), 0));
      // ทุกเสียงที่เล่นมาซ้อนกันอยู่ที่วินาทีแรก จึงดูแค่ว่าดัง ความดังทีละเสียงตรวจใน Rust แล้ว
      const fine = peak.every((p) => p > 0.05 && Number.isFinite(p));
      return fine ? true : [`ยอดคลื่น ${peak}`];
    },
    "กด M แล้วเงียบ เกมยังเล่นได้": async (g) => {
      await g.go(`#/play/${MAP}`);
      await g.until("แมพ", () => g.one(".ticket output").textContent === MAP);
      g.key("KeyM");
      const got = await hear(g, () => g.key("KeyD"), 900);
      g.key("KeyM");
      return got.length === 0 && /1/.test(g.one(".count").textContent ?? "") ? true : [got.join()];
    },
    เครื่องเสียงพังกลางทางแล้วเกมไม่พัง: async (g) => {
      const ear = win(g).__ear;
      if (!ear) return false;
      const say = g.win.console.warn;
      g.win.console.warn = () => {};
      ear.createBufferSource = () => {
        throw new Error("ตัวตรวจแกล้งให้เสียงพัง");
      };
      await again(g);
      g.key("KeyD");
      await sleep(900);
      g.win.console.warn = say;
      return !g.has(".lost") && /1/.test(g.one(".count").textContent ?? "");
    },
  },
};
