// เลื่อนทุกหน้าในทุกขนาดจอ ดูว่ามีอะไรทับ ล้น หรือเล็กเกินนิ้ว และแกล้งให้พังเพื่อดูว่าตัวตรวจเห็นจริง
import { type Game, MAP, SIZES } from "./kit";
import { HASH as LAB, labReady } from "./lab";
import { fillMaps, mapsReady } from "./maps";
import type { Suite } from "./run";

const every = SIZES.map((_, i) => i);
const clean = { "ไม่มีอะไรทับ ล้น หรือเล็กเกินนิ้ว ตลอดการเลื่อน": (g: Game) => g.sweep() };

/** ใส่สไตล์ที่พังชั่วคราว ตัวตรวจต้องเจอของผิดชนิดนั้น */
const spoil = (css: string, word: string) => async (g: Game) => {
  const style = g.doc.createElement("style");
  style.textContent = css;
  g.doc.head.append(style);
  const found = await g.sweep();
  style.remove();
  return found.some((f) => f.includes(word));
};

const pages: Record<string, Suite> = {
  "sweep-play": {
    name: "หน้าเล่น",
    hash: `#/play/${MAP}`,
    sizes: every,
    ready: async (g) => {
      await g.ready();
      await g.still();
    },
    steps: clean,
  },
  "sweep-maps": {
    name: "เลื่อนหน้าแมพที่เก็บ 14 ใบ",
    hash: "#/maps",
    sizes: every,
    before: () => fillMaps(14),
    ready: async (g) => {
      await mapsReady(g);
      await g.until("แสตมป์", () => g.all(".stamp").length === 14);
    },
    steps: clean,
  },
  "sweep-lab": { name: "เลื่อนหน้าเบื้องหลัง", hash: LAB, sizes: every, ready: labReady, steps: clean },
  "sweep-settings": {
    name: "กล่องตั้งค่ากางอยู่",
    hash: `#/play/${MAP}`,
    sizes: every,
    ready: async (g) => {
      await g.ready();
      await g.tap(".nav button:first-child");
      await g.still();
    },
    steps: clean,
  },
};
const english = Object.entries(pages).map(
  ([id, s]) => [`${id}-en`, { ...s, name: `${s.name} ภาษาอังกฤษ`, lang: "en" as const }] as const,
);

export const sweep: Record<string, Suite> = {
  ...pages,
  ...Object.fromEntries(english),
  spoil: {
    name: "แกล้งให้พัง ตัวตรวจต้องเห็น",
    hash: LAB,
    sizes: [1],
    ready: labReady,
    steps: {
      กระดานลอยทับแผงข้างล่าง: spoil(".bench { position: fixed !important; top: 0; left: 40px; width: 500px }", "ทับ"),
      แผงขยับขึ้นมาทับกัน: spoil(".panel { margin-top: -70px }", "ทับ"),
      ปุ่มเตี้ยกว่านิ้ว: spoil(".choice button { min-height: 0; height: 30px }", "เล็กไป"),
      ของล้นขอบจอ: spoil(".recipe-code { translate: 300px }", "ล้นจอ"),
      หัวข้อตกบรรทัด: spoil(".sheet-head h1 { width: 90px }", "หัวข้อตกบรรทัด"),
      ข้อความล้นปุ่ม: spoil(".choice button { width: 50px; white-space: nowrap }", "ข้อความล้นปุ่ม"),
    },
  },
};
