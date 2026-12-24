// ลิงก์และข้อมูลที่มาจากข้างนอก ผิดแบบไหนก็ต้องไม่พาเกมล้ม
import { type Game, MAP, sleep } from "./kit";
import { labReady } from "./lab";
import { mapsReady } from "./maps";
import type { Suite } from "./run";

const mapCode = (g: Game) => g.one(".ticket output").textContent;
const kept = (g: Game) => JSON.parse(g.win.localStorage.getItem("penguin-slide-maps") ?? "[]") as { code: string }[];

/** เปิดเกมจากลิงก์เสียตั้งแต่แรก ต้องเห็นคำบอก และกดสุ่มแมพใหม่เล่นต่อได้ */
const badLink = (link: string): Suite => ({
  name: `ลิงก์เสีย ${link}`,
  hash: `#/play/${link}`,
  sizes: [1, 3],
  ready: (g) => g.until("คำบอก", () => g.has(".lost"), 20_000),
  steps: {
    บอกว่ารหัสผิดแล้วเล่นต่อได้: async (g) => {
      const box = g.one(".lost").getBoundingClientRect();
      const seen = box.left >= 0 && box.right <= g.size.w && box.bottom <= g.size.h;
      const told = !/เกมสะดุด/.test(g.one(".lost").textContent ?? "");
      await g.tap(".lost button");
      await g.until("แมพใหม่", () => g.has(".ticket output") && g.win.location.hash === `#/play/${mapCode(g)}`, 20_000);
      return seen && told && !g.has(".lost") ? true : [`เห็นในจอ ${seen} บอกว่ารหัสผิด ${told}`];
    },
  },
});
export const bad: Record<string, Suite> = {
  "link-short": badLink("ABC"),
  "link-typo": badLink("01TP-2R0D"),
  "link-percent": badLink("%"),
};

export const loose: Suite = {
  name: "ลิงก์รหัสตัวเล็ก",
  hash: "#/play/01tp2r0c",
  sizes: [1],
  ready: (g) => g.ready(),
  steps: {
    "เปิดได้ และเขียนรหัสเป็นแบบเดียวกับที่อื่น": (g) =>
      mapCode(g) === MAP && g.win.location.hash === `#/play/${MAP}` ? true : [`${mapCode(g)} ${g.win.location.hash}`],
    เก็บแล้วไม่ซ้ำกับรหัสตัวใหญ่: async (g) => {
      await g.tap(".ticket button:last-child");
      await g.go(`#/play/${MAP}`);
      await sleep(400);
      return (
        kept(g)
          .map((m) => m.code)
          .join() === MAP && g.one(".ticket button:last-child").ariaPressed === "true"
      );
    },
    หน้าเบื้องหลังก็เขียนแบบเดียวกัน: async (g) => {
      await g.go("#/lab/01tp2r0c");
      await labReady(g);
      return g.one(".recipe-code output").textContent === MAP ? true : [g.one(".recipe-code output").textContent ?? ""];
    },
  },
};

export const badLab: Suite = {
  name: "ลิงก์เบื้องหลังเสีย",
  hash: "#/lab/ABC",
  sizes: [1, 3],
  ready: async (g) => {
    await g.until("คำบอก", () => g.has(".why"), 20_000);
    await g.still();
  },
  steps: {
    บอกว่ารหัสผิดแล้วสุ่มใหม่ได้: async (g) => {
      const told = g.one(".why").textContent;
      await g.tap(".mixer > button");
      await g.until("แมพใหม่", () => !g.has(".why") && g.has(".bench-board canvas"), 20_000);
      return !!told;
    },
  },
};

export const junk: Suite = {
  name: "ข้อมูลที่เก็บไว้เพี้ยน",
  hash: "#/maps",
  sizes: [1],
  before: () => {
    const good = { code: MAP, data: [7, 42, 1, 6, 1, 3, 6, 15, 26, 36, 41, 12, 28], at: 5 };
    const odd = [null, 7, "x", {}, { ...good, code: 9 }, { ...good, data: "7" }];
    const size = [1e9, -1, 0, 2.5, "7"].map((side, i) => ({ code: `0000-000${i}`, data: [side, 0, 1, 0, 0], at: i }));
    localStorage.setItem("penguin-slide-maps", JSON.stringify([...odd, ...size, good]));
    localStorage.setItem("penguin-slide-level", "99");
    localStorage.setItem("penguin-slide-sound", '{"music":"ดัง","effects":-4}');
    localStorage.setItem("penguin-slide-lang", "jp");
  },
  ready: mapsReady,
  steps: {
    แมพที่ดียังอยู่แมพเสียไม่ทำหน้าล้ม: (g) => g.all(".stamp").length === 1 && g.one(".stamp strong").textContent === MAP,
    ค่าความดังกลับเป็นค่าตั้งต้น: async (g) => {
      await g.go("#/play");
      await g.ready();
      await g.tap(".nav button:first-child");
      const shown = g.all(".settings b").map((b) => b.textContent);
      g.key("Escape");
      return shown.join() === "55,75" ? true : shown.map(String);
    },
    ระดับที่จำไว้เพี้ยนก็ยังได้แมพ: (g) => g.all(".levels button").filter((b) => b.ariaPressed === "true").length === 1,
    อีกหน้าต่างเก็บแมพแล้วหน้านี้รู้เอง: async (g) => {
      const now = mapCode(g);
      localStorage.setItem("penguin-slide-maps", JSON.stringify([{ code: now, data: [7, 0, 1, 0, 0], at: 1 }]));
      await sleep(200);
      return g.one(".ticket button:last-child").ariaPressed === "true";
    },
  },
};
