// ส่วนคำนวณของหน้าเว็บ เรียกตรงจากไฟล์จริง ไม่ผ่านหน้าจอ
import { PerspectiveCamera, Vector3 } from "three";
import { between, spot, unpack } from "../src/lib/board";
import { center, drawPlan } from "../src/lib/flat";
import { SIDES } from "../src/lib/words";
import { fitCamera } from "../src/scene/fitCamera";
import { type Extra, Idler } from "../src/scene/idle";
import { en } from "../src/text/en";
import { th } from "../src/text/th";
import init, { Game as Brain, makeLevel, readCode, Trace, writeCode } from "../src/wasm/slide";
import { MAP, SIZES } from "./kit";
import type { Suite } from "./run";

const fails = (run: () => unknown): string => {
  try {
    run();
  } catch (e) {
    return e instanceof Error ? e.message : String(e);
  }
  return "";
};
/** ข้อความทุกคำใน text รวมที่ต้องใส่ตัวเลขก่อน */
function said(v: unknown, path = ""): [string, string][] {
  if (typeof v === "string") return [[path, v]];
  if (typeof v === "function") return said(v(2, 3, 4), path);
  if (v && typeof v === "object") return Object.entries(v).flatMap(([k, x]) => said(x, `${path}.${k}`));
  return [];
}
const codes = () =>
  SIDES.flatMap((_, level) => Array.from({ length: 6 }, (_, i) => writeCode(level, 0, 0, 1000 + i * 77)));

export const units: Suite = {
  name: "ส่วนคำนวณ",
  hash: `#/play/${MAP}`,
  sizes: [1],
  ready: async (g) => {
    await init();
    await g.ready();
  },
  steps: {
    ช่องระหว่างทางครบทั้งสี่ทิศ: () =>
      `${between(8, 11, 7)}|${between(11, 8, 7)}|${between(3, 24, 7)}|${between(24, 3, 7)}|${between(5, 5, 7)}` ===
      "9,10,11|10,9,8|10,17,24|17,10,3|",
    กลางกระดานอยู่ตรงกลางฉาก: () =>
      SIDES.every((s) => spot((s * s - 1) / 2, s).join() === "0,0" && spot(0, s)[0] === -(s - 1) / 2) &&
      center(8, 7, 10).join() === "15,15",
    ภาพย่อกับกระดานที่เล่นเป็นแผ่นเดียวกัน: () =>
      codes().flatMap((code) => {
        const data = makeLevel(code);
        if (!data) return [`${code} ทำแมพไม่ได้`];
        const [plan, g] = [unpack(data), new Brain(data)];
        const same = plan.side === g.side && plan.start === g.start && plan.goal === g.goal;
        const ok = same && plan.tiles.join() === g.tiles.join();
        g.free();
        return ok ? [] : [code];
      }),
    ภาพย่อวาดของครบทุกชนิด: () => {
      const c = document.createElement("canvas").getContext("2d", { willReadFrequently: true });
      if (!c) return false;
      c.canvas.width = c.canvas.height = 500;
      // ทุกช่องที่เทียบอยู่บนพื้นสีเดียวกัน ต่างกันได้เพราะของในช่องเท่านั้น
      const tiles = new Uint8Array(25);
      [tiles[2], tiles[4], tiles[6]] = [1, 2, 3];
      drawPlan(c, { side: 5, tiles, start: 8, goal: 10 }, 500);
      const prints = [0, 2, 4, 6, 8, 10].map((cell) => {
        const [x, y] = center(cell, 5, 100);
        const d = c.getImageData(x - 40, y - 40, 80, 80).data;
        return [0, 1, 2].map((k) => d.reduce((n, v, i) => (i % 4 === k ? n + v : n), 0) >> 14).join();
      });
      return new Set(prints).size === 6 ? true : prints;
    },
    กล้องเห็นกระดานเต็มแผ่นและไม่เล็กเกินไป: () => {
      const bad: string[] = [];
      for (const { name, w, h } of SIZES)
        for (const side of SIDES)
          for (const free of [
            { left: 0, top: 70, right: w, bottom: h - 90 },
            { left: 0, top: 60, right: w * 0.7, bottom: h },
          ]) {
            const cam = new PerspectiveCamera(30, 1, 0.5, 140);
            fitCamera(cam, side, w, h, free);
            const half = side / 2;
            const spots = [
              [-half, -half],
              [half, -half],
              [-half, half],
              [half, half],
            ].map(([x = 0, z = 0]) => {
              const p = new Vector3(x, 0, z).project(cam);
              return [((p.x + 1) / 2) * w, ((1 - p.y) / 2) * h] as const;
            });
            const [xs, ys] = [spots.map((s) => s[0]), spots.map((s) => s[1])];
            const [l, r, t, b] = [Math.min(...xs), Math.max(...xs), Math.min(...ys), Math.max(...ys)];
            const inside = l > free.left - 1 && r < free.right + 1 && t > free.top - 1 && b < free.bottom + 1;
            const fill = Math.max((r - l) / (free.right - free.left), (b - t) / (free.bottom - free.top));
            if (!inside || fill < 0.75) bad.push(`${name} ด้าน ${side} เต็ม ${fill.toFixed(2)} ในกรอบ ${inside}`);
          }
      return bad;
    },
    เพนกวินทักก่อนเสมอแล้วเล่นครบทุกท่า: () => {
      const acts: string[] = [];
      const who = new Idler((a) => acts.push(a));
      for (let t = 0; t < 1500; t += 0.05) who.pose(t);
      const twice = acts.some((a, i) => a === acts[i - 1]);
      return acts[0] === "wave" && !twice && new Set(acts).size === 7 ? true : [acts.slice(0, 30).join()];
    },
    ท่ายืนรอขยับลื่นไม่กระตุก: () => {
      const bad = new Set<string>();
      let act = "";
      const who = new Idler((a) => {
        act = a;
      });
      let last: Extra = who.pose(0);
      for (let t = 1 / 120; t < 900; t += 1 / 120) {
        const now = who.pose(t);
        for (const k of Object.keys(now) as (keyof Extra)[]) {
          const turn = Math.PI * 2;
          let gap = Math.abs(now[k] - last[k]);
          if (k === "yaw") gap = Math.min(gap, Math.abs(gap - turn));
          if (!Number.isFinite(now[k]) || gap > 0.2) bad.add(`${act} ${k} กระโดด ${gap.toFixed(2)}`);
        }
        last = now;
      }
      return [...bad];
    },
    มีเรื่องอื่นทำแล้วเลิกท่าทันที: () => {
      const who = new Idler(() => {});
      who.pose(0);
      const waving = who.pose(1.5).right !== who.pose(0.1).right || who.pose(2).greet > 0;
      who.stop();
      return waving && who.pose(2.1).right === 0 && who.pose(2.1).greet === 0;
    },
    ความผิดของรหัสทุกแบบมีคำอธิบายสองภาษา: () => {
      // ตัวสุดท้ายเป็นรหัสของตัวสุ่มรุ่นอื่นที่ตัวตรวจถูกต้อง
      const names = ["ABC", "0000-00U0", "01TP-2R0D", "8000-0002"].map((c) => fails(() => readCode(c)));
      const want = "length,letter,mistyped,unknown";
      if (names.join() !== want) return [names.join()];
      return [...names, "none"].every((n) => th.code.errors[n] && en.code.errors[n]);
    },
    ข้อมูลแมพเสียแล้วบอกว่าเสียไม่เปิดมั่ว: () => {
      const good = makeLevel(MAP) ?? new Uint32Array();
      const cut = fails(() => new Brain(good.slice(0, 9)));
      return cut === "broken level" && fails(() => new Trace("ABC")) === "code" && !makeLevel("ABC");
    },
    คำสองภาษามีจำนวนเท่ากันทุกหมวด: () => {
      const [a, b] = [said(th), said(en)];
      const lost = a.filter(([k]) => !b.some(([j]) => j === k)).map(([k]) => `อังกฤษขาด ${k}`);
      const extra = b.filter(([k]) => !a.some(([j]) => j === k)).map(([k]) => `ไทยขาด ${k}`);
      const blank = [...a, ...b].filter(([, v]) => !v.trim()).map(([k]) => `ว่าง ${k}`);
      const size = [th, en].every(
        (t) => t.levels.length === 4 && t.methods.length === 5 && t.densities.length === 4 && t.rejects.length === 5,
      );
      return size ? [...lost, ...extra, ...blank] : ["จำนวนชื่อระดับหรือวิธีไม่ครบ"];
    },
    "คำไทยไม่มีเครื่องหมายต้องห้าม และไม่มีคำค้างแบบ undefined": () => [
      ...said(th).flatMap(([k, v]) => (/[?·…—/]|ค่ะ|ครับ/.test(v) ? [`${k} ${v}`] : [])),
      ...[...said(th), ...said(en)].flatMap(([k, v]) => (/undefined|NaN|\[object/.test(v) ? [`${k} ${v}`] : [])),
      ...said(en).flatMap(([k, v]) => (/[\u0E00-\u0E7F]/.test(v) && k !== ".toOther" ? [`${k} ${v}`] : [])),
    ],
  },
};
