// หน้าเบื้องหลัง
import { type Game, MAP, sleep } from "./kit";
import type { Suite } from "./run";

export const HASH = `#/lab/${MAP}`;
export const labReady = async (g: Game) => {
  await g.until("กระดานเบื้องหลัง", () => g.has(".bench-board canvas"));
  await g.until("ตารางเทียบ", () => !g.has(".compare .wait"), 60_000);
  await g.still();
};
const at = (g: Game) => Number((g.one(".bench .slide") as HTMLInputElement).value);
const code = (g: Game) => g.one(".recipe-code output").textContent;

export const lab: Suite = {
  name: "หน้าเบื้องหลัง",
  hash: HASH,
  sizes: [1, 3],
  ready: labReady,
  steps: {
    เปิดมาอยู่บนสุดของหน้า: (g) => g.one(".sheet-scroll").scrollTop === 0,
    เล่นเองทีละขั้น: async (g) => {
      await g.tap(".steps li:first-child button");
      const from = at(g);
      await sleep(700);
      return at(g) > from;
    },
    กดหยุดแล้วหยุดจริง: async (g) => {
      const toggle = g.one('.bench-keys [data-tone="fish"]');
      await g.tap(toggle);
      const from = at(g);
      await sleep(700);
      return at(g) === from;
    },
    เดินหน้าถอยหลังทีละขั้น: async (g) => {
      const [first, back, , next] = g.all(".bench-keys button") as [HTMLElement, HTMLElement, HTMLElement, HTMLElement];
      await g.tap(first);
      await g.tap(next);
      await g.tap(next);
      const two = at(g);
      await g.tap(back);
      return two === 2 && at(g) === 1;
    },
    ลากแถบเวลาไปท้ายสุดเห็นขั้นเฉลย: async (g) => {
      const slide = g.one(".bench .slide") as HTMLInputElement;
      await g.fill(".bench .slide", slide.max);
      return g.one(".steps li:last-child").dataset.on === "true";
    },
    ปรับความเร็วได้: async (g) => {
      const speed = g.one(".bench-keys button:last-child");
      const from = speed.textContent;
      await g.tap(speed);
      return speed.textContent !== from;
    },
    เลื่อนแล้วกระดานตามเฉพาะท่อนบน: async (g) => {
      const scroll = g.one(".sheet-scroll");
      const board = g.one(".bench-board");
      const wide = getComputedStyle(g.one(".bench")).position === "sticky";
      scroll.scrollTop = 200;
      await sleep(60);
      const stays = board.getBoundingClientRect().top > -2;
      scroll.scrollTop = scroll.scrollHeight;
      await sleep(60);
      const gone = board.getBoundingClientRect().bottom < 0;
      scroll.scrollTop = 0;
      return (stays || !wide) && gone;
    },
    เลือกระดับแล้วได้แมพใหม่: async (g) => {
      const old = code(g);
      await g.tap(".mixer fieldset:nth-of-type(1) button:nth-of-type(2)");
      await g.until("รหัสใหม่", () => code(g) !== old);
      return g.one(".mixer fieldset:nth-of-type(1) button:nth-of-type(2)").getAttribute("aria-pressed") === "true";
    },
    กดวิธีในตารางแล้วได้แมพของวิธีนั้น: async (g) => {
      await g.until("ตารางเทียบ", () => !g.has(".compare .wait"), 60_000);
      const old = code(g);
      await g.tap(".compare tbody tr:nth-child(3) button");
      await g.until("รหัสใหม่", () => code(g) !== old);
      return g.one(".compare tbody tr:nth-child(3)").dataset.on === "true";
    },
    ใส่รหัสดูแมพนั้น: async (g) => {
      await g.fill("#code", MAP);
      await g.tap(".mixer .codebox button");
      await g.until("รหัสที่ใส่", () => code(g) === MAP);
      return true;
    },
    กดเล่นแมพนี้แล้วไปหน้าเล่น: async (g) => {
      await g.tap('.recipe-code [data-tone="fish"]');
      await g.until("หน้าเล่น", () => !g.has(".sheet"));
      return g.win.location.hash === `#/play/${MAP}`;
    },
  },
};
