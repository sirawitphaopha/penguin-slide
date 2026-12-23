// เปลี่ยนภาษา และหน้าอังกฤษต้องไม่มีคำไทยหลุด
import { type Game, MAP, sleep } from "./kit";
import { HASH as LAB, labReady } from "./lab";
import { mapsReady } from "./maps";
import type { Suite } from "./run";

const button = (g: Game) => g.all(".lang").find((b) => b.checkVisibility() && !b.closest("[inert]")) as HTMLElement;
const THAI = /[\u0E00-\u0E7F]/;
/** คำไทยที่ยังเห็นหรือตัวอ่านหน้าจอยังอ่าน ยกเว้นในปุ่มเปลี่ยนภาษาเอง */
function thaiLeft(g: Game): string[] {
  const out = new Set<string>();
  const walk = g.doc.createTreeWalker(g.doc.body, 4);
  for (let n = walk.nextNode(); n; n = walk.nextNode())
    if (THAI.test(n.nodeValue ?? "") && !n.parentElement?.closest(".lang, script, style")) out.add(n.nodeValue ?? "");
  for (const el of g.all("[aria-label], [title], [placeholder]"))
    for (const a of ["aria-label", "title", "placeholder"])
      if (THAI.test(el.getAttribute(a) ?? "") && !el.closest(".lang")) out.add(`${a} ${el.getAttribute(a)}`);
  return [...out];
}

export const lang: Suite = {
  name: "เปลี่ยนภาษา",
  hash: `#/play/${MAP}`,
  sizes: [1, 3],
  ready: (g) => g.ready(),
  steps: {
    กดแล้วเป็นอังกฤษทั้งหน้าเล่น: async (g) => {
      const before = g.doc.title;
      await g.tap(button(g));
      const left = thaiLeft(g);
      return left.length ? left : g.doc.documentElement.lang === "en" && g.doc.title !== before;
    },
    เปลี่ยนภาษาแล้วแมพกับจำนวนครั้งยังอยู่: async (g) => {
      g.key("KeyD");
      await sleep(900);
      const was = g.one(".count").textContent;
      await g.tap(button(g));
      const thai = g.doc.documentElement.lang === "th";
      await g.tap(button(g));
      return thai && g.one(".count").textContent === was && g.one(".ticket output").textContent === MAP;
    },
    "ใบ้ ตกหลุม และกล่องตั้งค่า ไม่มีคำไทย": async (g) => {
      const out: string[] = [];
      g.key("KeyR");
      await sleep(300);
      g.key("KeyH");
      await sleep(100);
      out.push(...thaiLeft(g));
      g.key("KeyW");
      await g.until("แผ่นตกหลุม", () => g.has(".result"), 3000);
      out.push(...thaiLeft(g));
      await g.tap(".nav button:first-child");
      out.push(...thaiLeft(g));
      g.key("Escape");
      return out;
    },
    ได้ปลาไม่มีคำไทย: async (g) => {
      await g.tap(".result .row button:nth-child(2)");
      await sleep(400);
      for (const k of ["KeyD", "KeyW", "KeyA", "KeyW", "KeyD"]) {
        g.key(k);
        await sleep(900);
      }
      return g.has(".digits") ? thaiLeft(g) : false;
    },
    "หน้าแมพ รหัสผิด และหน้าเบื้องหลัง ไม่มีคำไทย": async (g) => {
      await g.go("#/maps");
      await mapsReady(g);
      const out = thaiLeft(g);
      await g.fill("#code", "ABC");
      await g.tap(".codebox button");
      out.push(...thaiLeft(g));
      await g.go(LAB);
      await labReady(g);
      return [...out, ...thaiLeft(g)];
    },
    กดกลับเป็นไทยจากหน้าเบื้องหลังได้: async (g) => {
      await g.tap(button(g));
      return THAI.test(g.one(".sheet-head h1").textContent ?? "");
    },
    เปิดใหม่ยังเป็นภาษาที่เลือก: async (g) => {
      await g.tap(button(g));
      const again = await reopen(g);
      return again.doc.documentElement.lang === "en";
    },
  },
};
async function reopen(g: Game) {
  const load = new Promise((r) => g.frame.addEventListener("load", r, { once: true }));
  g.win.location.reload();
  await load;
  return g;
}
