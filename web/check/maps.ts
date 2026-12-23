// แมพที่เก็บ ช่องรหัส และหน้าสำรองตอนเกมพัง
import { type Game, MAP, sleep } from "./kit";
import type { Suite } from "./run";

const HASH = "#/maps";
const KEY = "penguin-slide-maps";
const why = (g: Game) => g.one("#code-why").textContent ?? "";
const stamps = (g: Game) => g.all(".stamp").length;
export const mapsReady = async (g: Game) => {
  await g.until("หน้าแมพ", () => g.has(".sheet .codebox"));
  await g.still();
};
/** แมพปลอมหลายใบ ให้หน้ายาวจนต้องเลื่อน · ข้อมูลคือ ด้าน เริ่ม ปลา จำนวนหิน จำนวนหนาม แล้วตามด้วยช่อง */
export function fillMaps(count: number) {
  const data = [7, 42, 1, 6, 1, 3, 6, 15, 26, 36, 41, 12, 28];
  const list = Array.from({ length: count }, (_, i) => ({ code: `01TP-2R${String(i).padStart(2, "0")}`, data, at: i }));
  localStorage.setItem(KEY, JSON.stringify(list));
}

const refuse = (text: string) => async (g: Game) => {
  await g.fill("#code", text);
  await g.tap(".codebox button");
  return why(g).length > 0 && g.one("#code").getAttribute("aria-invalid") === "true" && g.has(".sheet");
};

export const maps: Suite = {
  name: "แมพที่เก็บ",
  hash: `#/play/${MAP}`,
  sizes: [1, 3],
  ready: (g) => g.ready(),
  steps: {
    "ยังไม่มีแมพ บอกวิธีเก็บ": async (g) => {
      await g.tap(".nav button:nth-child(2)");
      await mapsReady(g);
      return g.has(".empty") && stamps(g) === 0;
    },
    "รหัสสั้นไป บอกว่าผิด": refuse("ABC"),
    "มีตัวที่ใช้ไม่ได้ บอกว่าผิด": refuse("0000-00U0"),
    "พิมพ์ผิดหนึ่งตัว บอกว่าผิด": refuse("01TP-2R0D"),
    พิมพ์ใหม่แล้วคำเตือนหาย: async (g) => {
      await g.fill("#code", "0");
      return why(g) === "";
    },
    "ลืมสลับแป้นไทย ก็เปิดแมพได้": async (g) => {
      // 01TP-2R0C พิมพ์ด้วยแป้นเกษมณี
      await g.fill("#code", "จๅธญข/ฑจฉ");
      await g.tap(".codebox button");
      await g.until("หน้าเล่น", () => !g.has(".sheet"), 4000);
      return g.win.location.hash === `#/play/${MAP}`;
    },
    เก็บแมพแล้วขึ้นในหน้านี้: async (g) => {
      await g.tap(".ticket button:last-child");
      await g.tap(".nav button:nth-child(2)");
      await mapsReady(g);
      return stamps(g) === 1 && g.one(".stamp strong").textContent === MAP;
    },
    "ถามก่อนนำออก กด Esc แล้วยังอยู่": async (g) => {
      await g.tap(".ice-remove");
      const asked = g.has(".stamp-ask");
      g.key("Escape");
      await sleep(80);
      return asked && !g.has(".stamp-ask") && stamps(g) === 1;
    },
    ยืนยันแล้วแมพออกไป: async (g) => {
      await g.tap(".ice-remove");
      await g.tap(".stamp-ask button");
      return stamps(g) === 0 && g.has(".empty");
    },
    กลับไปเล่นได้: async (g) => {
      await g.tap('.sheet-head [data-tone="fish"]');
      await g.until("หน้าเล่น", () => !g.has(".sheet"), 4000);
      return true;
    },
  },
};

export const broken: Suite = {
  name: "เกมพัง",
  hash: `#/play/${MAP}`,
  sizes: [3],
  ready: (g) => g.ready(),
  before: () => localStorage.setItem(KEY, "{พัง"),
  steps: {
    ข้อมูลแมพที่เก็บเสียแล้วเกมยังเปิดได้: async (g) => {
      await g.go(HASH);
      await mapsReady(g);
      return g.has(".empty");
    },
    "วาดหน้าไม่สำเร็จ ขึ้นหน้าสำรองพร้อมปุ่มเปิดใหม่": async (g) => {
      g.win.HTMLCanvasElement.prototype.getContext = () => {
        throw new Error("ตัวตรวจแกล้งให้พัง");
      };
      g.win.location.hash = `#/lab/${MAP}`;
      await g.until("หน้าสำรอง", () => g.has("#root > .lost button"));
      g.errors.length = 0;
      const r = g.one("#root > .lost button").getBoundingClientRect();
      return r.width > 44 && r.right <= g.size.w && r.bottom <= g.size.h;
    },
  },
};
