// แป้นพิมพ์ การจำระดับ การเก็บ การคัดลอก ตอนจบแบบหัวใจหมด และภาพสามมิติ
import { PerspectiveCamera, Vector3 } from "three";
import { spot } from "../src/lib/board";
import { fitCamera } from "../src/scene/fitCamera";
import { type Game, MAP, SIZES, sleep } from "./kit";
import type { Suite } from "./run";

const presses = (g: Game) => Number(g.one(".count").textContent?.split("/")[0]);
const hearts = (g: Game) => Number(g.one(".hearts").ariaLabel?.match(/\d+/)?.[0]);
const mapCode = (g: Game) => g.one(".ticket output").textContent;
const fresh = async (g: Game) => {
  g.key("KeyR");
  await g.until("เริ่มใหม่", () => presses(g) === 0 && !g.has(".result"), 3000);
  await sleep(250);
};
const level = (g: Game) => g.all(".levels button").findIndex((b) => b.ariaPressed === "true");

/** ภาพจากฉากสามมิติ อ่านในจังหวะวาดเดียวกับเกม ช้ากว่านั้นโครมล้างภาพทิ้ง */
function snap(g: Game): Promise<ImageData> {
  return new Promise((done, fail) => {
    g.win.requestAnimationFrame(() => {
      const c = document.createElement("canvas").getContext("2d");
      const from = g.one("canvas[data-engine]") as HTMLCanvasElement;
      if (!c) return fail(new Error("ไม่มีที่วาด"));
      c.canvas.width = 600;
      c.canvas.height = Math.round((600 * g.size.h) / g.size.w);
      c.drawImage(from, 0, 0, c.canvas.width, c.canvas.height);
      done(c.getImageData(0, 0, c.canvas.width, c.canvas.height));
    });
  });
}
const count = (d: ImageData, is: (r: number, g: number, b: number) => boolean) => {
  let n = 0;
  for (let i = 0; i < d.data.length; i += 4) if (is(d.data[i] ?? 0, d.data[i + 1] ?? 0, d.data[i + 2] ?? 0)) n++;
  return n;
};
/** ตัดเฉพาะช่องหนึ่งของกระดานออกมา ใช้กล้องตัวเดียวกับเกมหาว่าช่องนั้นอยู่ตรงไหนของจอ */
function around(g: Game, d: ImageData, cell: number, side: number): ImageData {
  const cam = new PerspectiveCamera(30, 1, 0.5, 140);
  fitCamera(cam, side, g.size.w, g.size.h, g.one(".hole").getBoundingClientRect());
  const [x, z] = spot(cell, side);
  const at = [-0.5, 0.5].map((off) => new Vector3(x + off, 0.4, z).project(cam));
  const [l = 0, r = 0] = at.map((p) => ((p.x + 1) / 2) * d.width);
  const y = ((1 - (at[0]?.y ?? 0)) / 2) * d.height;
  const wide = Math.max(4, Math.round(r - l));
  const c = document.createElement("canvas").getContext("2d");
  if (!c) return d;
  [c.canvas.width, c.canvas.height] = [d.width, d.height];
  c.putImageData(d, 0, 0);
  return c.getImageData(Math.round(l), Math.round(y - wide / 2), wide, wide);
}
const changed = (a: ImageData, b: ImageData) =>
  a.data.reduce((n, v, i) => n + (Math.abs(v - (b.data[i] ?? 0)) > 24 ? 1 : 0), 0);

export const hands: Suite = {
  name: "แป้นพิมพ์และการจำ",
  hash: `#/play/${MAP}`,
  sizes: [1, 3],
  ready: (g) => g.ready(),
  steps: {
    กดรัวตอนกำลังไถลแล้วต่อคิวให้: async (g) => {
      g.key("ArrowRight");
      await sleep(30);
      g.key("KeyW");
      await sleep(1800);
      return presses(g) === 2;
    },
    "กด Z ย้อน จำนวนครั้งยังนับอยู่": async (g) => {
      g.key("KeyZ");
      await sleep(200);
      return presses(g) === 2 && g.one(".tools button").ariaDisabled !== "true";
    },
    กดค้างนับครั้งเดียว: async (g) => {
      await fresh(g);
      g.key("KeyD");
      for (let i = 0; i < 5; i++) g.key("KeyD", { repeat: true });
      await sleep(1000);
      return presses(g) === 1;
    },
    "คำสั่งของเบราว์เซอร์อย่าง Ctrl R ไม่โดนเกมแย่ง": async (g) => {
      for (const k of ["KeyR", "KeyZ", "KeyN"]) g.key(k, { ctrlKey: true });
      await sleep(300);
      return presses(g) === 1 && mapCode(g) === MAP;
    },
    "ลูกศรลงกับซ้าย และ A S ไปทิศถูก": async (g) => {
      // ขวา แล้วซ้าย กลับมาที่เดิม ใบ้ต้องบอกเหลือเท่าตอนเริ่ม
      const left = async () => {
        g.key("KeyH");
        await sleep(120);
        return g.one(".say").textContent;
      };
      await fresh(g);
      const home = await left();
      const seen: (string | null)[] = [];
      for (const [go, back] of [
        ["KeyD", "ArrowLeft"],
        ["ArrowRight", "KeyA"],
      ]) {
        g.key(go ?? "");
        await sleep(900);
        g.key(back ?? "");
        await sleep(900);
        seen.push(await left());
      }
      return seen.every((s) => s === home) ? true : [String(home), ...seen.map(String)];
    },
    กดสุ่มติดกันหลายครั้งแล้วแมพนิ่ง: async (g) => {
      // เดิมกดครั้งที่สองแล้วแมพสลับไปมาสองใบไม่หยุด
      const seen: (string | null)[] = [mapCode(g)];
      const eye = setInterval(() => mapCode(g) !== seen.at(-1) && seen.push(mapCode(g)), 10);
      for (const wait of [1500, 1500, 1500, 40, 40, 2500]) {
        g.key("KeyN");
        await sleep(wait);
      }
      clearInterval(eye);
      const twice = seen.length !== new Set(seen).size;
      return !twice && seen.length >= 5 && seen.length <= 7 && g.win.location.hash === `#/play/${mapCode(g)}`
        ? true
        : [`แมพที่ขึ้น ${seen}`];
    },
    กดย้อนกลับของเบราว์เซอร์แล้วได้หน้าเดิม: async (g) => {
      const now = mapCode(g);
      await g.go("#/maps");
      g.win.history.back();
      await g.until("หน้าเล่น", () => !g.has(".sheet"), 4000);
      return mapCode(g) === now && g.win.location.hash === `#/play/${now}`;
    },
    ครบสี่ระดับได้กระดานตรงระดับ: async (g) => {
      const out: string[] = [];
      for (const [i, side] of [7, 9, 11, 13].entries()) {
        const old = mapCode(g);
        await g.tap(`.levels button:nth-child(${i + 1})`);
        await g.until("แมพใหม่", () => mapCode(g) !== old, 20_000);
        if (level(g) !== i || !g.all(".levels small")[i]?.textContent?.startsWith(`${side} `)) out.push(`ระดับ ${i}`);
        const best = Number(g.one(".count").textContent?.split("/")[1]);
        const [low = 0, high = 0] =
          [
            [4, 5],
            [6, 8],
            [9, 11],
            [12, 18],
          ][i] ?? [];
        if (best < low || best > high) out.push(`ระดับ ${i} เฉลย ${best}`);
      }
      return out;
    },
    เปิดเกมใหม่ได้ระดับที่เล่นล่าสุด: async (g) => {
      const load = new Promise((r) => g.frame.addEventListener("load", r, { once: true }));
      g.frame.src = `/index.html?t=${performance.now()}`;
      await load;
      await g.ready();
      return level(g) === 3;
    },
  },
};

export const queue: Suite = {
  name: "หัวใจตอนกดรัว",
  hash: "#/play/0000-0012",
  sizes: [1],
  ready: (g) => g.ready(),
  steps: {
    โดนหนามในท่าที่ต่อคิวไว้หัวใจลดทีละดวง: async (g) => {
      // เดิมหัวใจบนจอขึ้น 2 แล้ว 0 แล้วเด้งกลับเป็น 1
      g.key("KeyA");
      await sleep(1000);
      const seen = [hearts(g)];
      const eye = setInterval(() => hearts(g) !== seen.at(-1) && seen.push(hearts(g)), 8);
      g.key("KeyW");
      await sleep(30);
      g.key("KeyD");
      await sleep(2200);
      clearInterval(eye);
      return presses(g) === 3 && seen.join() === "2,1" ? true : [`หัวใจบนจอ ${seen} กด ${presses(g)}`];
    },
  },
};

export const hurt: Suite = {
  name: "หัวใจหมด",
  hash: "#/play/0000-0012",
  sizes: SIZES.map((_, i) => i),
  ready: (g) => g.ready(),
  steps: {
    "โดนหนามครบสามครั้งแล้วจบ ย้อนได้หัวใจคืนหนึ่งดวง": async (g) => {
      const seen = [hearts(g)];
      for (const k of ["KeyA", "KeyW", "KeyD", "KeyA", "KeyD"]) {
        g.key(k);
        await sleep(950);
        seen.push(hearts(g));
      }
      await g.until("แผ่นหัวใจหมด", () => g.has(".result"), 3000);
      await g.still();
      const covered = [...g.misfits(), ...g.overlaps()];
      const title = g.one(".result h2").textContent;
      await g.tap(".result .row button");
      await sleep(400);
      if (covered.length) return covered;
      const down = seen.every((h, i) => i === 0 || h <= (seen[i - 1] ?? 3));
      return seen.at(-1) === 0 && down && title === "หัวใจหมดแล้ว" && hearts(g) === 1 ? true : [`${seen} ${title}`];
    },
  },
};

const clip = (g: Game, write: (text: string) => Promise<void>) =>
  Object.defineProperty(g.win.navigator, "clipboard", { configurable: true, value: { writeText: write } });
export const keep: Suite = {
  name: "คัดลอกและเก็บ",
  hash: `#/play/${MAP}`,
  sizes: [1, 3],
  ready: (g) => g.ready(),
  steps: {
    คัดลอกได้รหัสตรงและบอกว่าคัดลอกแล้ว: async (g) => {
      let got = "";
      clip(g, async (text) => {
        got = text;
      });
      const b = g.one(".ticket button");
      const before = b.ariaLabel;
      await g.tap(b);
      return got === MAP && b.ariaLabel !== before;
    },
    เบราว์เซอร์ไม่ให้คัดลอกแล้วบอกตรงๆ: async (g) => {
      await sleep(1700);
      const b = g.one(".ticket button");
      const before = b.ariaLabel;
      const out: string[] = [];
      clip(g, () => Promise.reject(new Error("ไม่อนุญาต")));
      await g.tap(b);
      await sleep(80);
      if (b.ariaLabel === before || b.ariaLabel === "คัดลอกแล้ว") out.push(`ไม่อนุญาต ขึ้นว่า ${b.ariaLabel}`);
      await sleep(1700);
      // เปิดผ่านที่อยู่ในวงแลนที่ไม่ใช่ https เบราว์เซอร์ไม่มีคลิปบอร์ดให้เลย
      Object.defineProperty(g.win.navigator, "clipboard", { configurable: true, value: undefined });
      await g.tap(b);
      await sleep(80);
      if (b.ariaLabel === before || b.ariaLabel === "คัดลอกแล้ว") out.push(`ไม่มีคลิปบอร์ด ขึ้นว่า ${b.ariaLabel}`);
      return out;
    },
    พื้นที่เต็มแล้วเตือนเก็บได้แล้วคำเตือนหาย: async (g) => {
      const store = g.win.Storage.prototype;
      const real = store.setItem;
      store.setItem = () => {
        throw new Error("เต็ม");
      };
      const mark = ".ticket button:last-child";
      await g.tap(mark);
      const warned = g.has(".kit [role=alert]") && g.one(mark).ariaPressed === "false";
      const covered = [...g.misfits(), ...g.overlaps()];
      store.setItem = real;
      await g.tap(mark);
      const gone = !g.has(".kit [role=alert]") && g.one(mark).ariaPressed === "true";
      return covered.length ? covered : warned && gone ? true : [`เตือน ${warned} แล้วหาย ${gone}`];
    },
  },
};

export const picture: Suite = {
  name: "ภาพสามมิติ",
  hash: `#/play/${MAP}`,
  sizes: SIZES.map((_, i) => i),
  ready: async (g) => {
    await g.ready();
    await sleep(1500);
  },
  steps: {
    "วาดออกมาครบ น้ำแข็งฟ้า ปลาส้ม เพนกวินเข้ม": async (g) => {
      const d = await snap(g);
      const seen = {
        ฟ้า: count(d, (r, gr, b) => b > r + 25 && gr > r),
        // แมพนี้ปลาอยู่ช่อง 1 เพนกวินเริ่มช่อง 42 ดูเฉพาะช่องนั้น สีจากที่อื่นจะได้ไม่ปน
        ส้มตรงช่องปลา: count(around(g, d, 1, 7), (r, gr, b) => r > 170 && gr < 165 && b < 110),
        เข้มตรงช่องเพนกวิน: count(around(g, d, 42, 7), (r, gr, b) => r + gr + b < 230),
        ขาว: count(d, (r, gr, b) => Math.min(r, gr, b) > 205),
      };
      const lost = Object.entries(seen).filter(([k, n]) => n < (k === "ฟ้า" ? 13_000 : 20));
      return lost.map(([k, n]) => `สี${k}มีแค่ ${n} จุด`);
    },
    ยืนรออยู่ก็ยังขยับ: async (g) => {
      const a = await snap(g);
      await sleep(900);
      // ดูเฉพาะตัวเพนกวิน หิมะที่ตกอยู่ทั่วจอไม่นับ
      return changed(around(g, a, 42, 7), around(g, await snap(g), 42, 7)) > 40;
    },
    ไถลแล้วภาพเปลี่ยนตาม: async (g) => {
      const a = await snap(g);
      g.key("KeyD");
      await sleep(1000);
      const dark = (d: ImageData) => count(around(g, d, 42, 7), (r, gr, b) => r + gr + b < 230);
      const [before, after] = [dark(a), dark(await snap(g))];
      return after < before / 2 ? true : [`ช่องเริ่มยังมีสีเพนกวิน ${after} จาก ${before}`];
    },
    เปิดหน้าอื่นทับแล้วฉากหยุดพักกลับมาแล้วเล่นต่อ: async (g) => {
      await g.go("#/maps");
      await sleep(700);
      await g.go(`#/play/${MAP}`);
      await g.until("กลับหน้าเล่น", () => !g.has(".sheet"), 4000);
      await sleep(300);
      return count(await snap(g), (r, gr, b) => b > r + 25 && gr > r) > 13_000;
    },
  },
};
