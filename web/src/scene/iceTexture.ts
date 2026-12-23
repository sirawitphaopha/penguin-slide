// ลายผิวน้ำแข็ง ตารางสลับสีให้เล็งแถวได้ รอยแตก ฝ้า และรอยขูด
import { CanvasTexture, SRGBColorSpace } from "three";

function dice(seed: number) {
  let s = seed >>> 0;
  return () => {
    s = (s * 1664525 + 1013904223) >>> 0;
    return s / 4294967296;
  };
}

export function iceTexture(side: number): CanvasTexture {
  const cell = side > 9 ? 112 : 144;
  const size = cell * side;
  const cv = document.createElement("canvas");
  cv.width = cv.height = size;
  const c = cv.getContext("2d");
  const rnd = dice(side * 97);
  if (c) {
    for (let p = 0; p < side * side; p++) {
      const x = (p % side) * cell;
      const y = Math.floor(p / side) * cell;
      c.fillStyle = ((p % side) + Math.floor(p / side)) & 1 ? "#62b8de" : "#90d3ee";
      c.fillRect(x, y, cell, cell);
    }
    // ความลึกในเนื้อน้ำแข็ง
    for (let i = 0; i < side * 7; i++) {
      const [x, y, r] = [rnd() * size, rnd() * size, cell * (0.3 + rnd() * 0.9)];
      const g = c.createRadialGradient(x, y, 0, x, y, r);
      const deep = rnd() < 0.5;
      g.addColorStop(0, deep ? "rgba(20,104,156,.26)" : "rgba(235,250,255,.26)");
      g.addColorStop(1, "rgba(255,255,255,0)");
      c.fillStyle = g;
      c.fillRect(x - r, y - r, r * 2, r * 2);
    }
    c.lineCap = "round";
    // รอยแตกแตกแขนง
    const crack = (x: number, y: number, a: number, len: number, w: number) => {
      c.beginPath();
      c.moveTo(x, y);
      for (let k = 0; k < len; k++) {
        a += (rnd() - 0.5) * 0.9;
        x += Math.cos(a) * cell * 0.2;
        y += Math.sin(a) * cell * 0.2;
        c.lineTo(x, y);
        if (w > 1.2 && rnd() < 0.3) {
          c.stroke();
          crack(x, y, a + (rnd() < 0.5 ? 0.9 : -0.9), len * 0.4, w * 0.5);
          c.lineWidth = w;
          c.beginPath();
          c.moveTo(x, y);
        }
      }
      c.stroke();
    };
    for (let i = 0; i < side * 0.9; i++) {
      c.strokeStyle = `rgba(255,255,255,${0.35 + rnd() * 0.4})`;
      c.lineWidth = 2.6;
      crack(rnd() * size, rnd() * size, rnd() * 6.3, 5 + rnd() * 9, 2.6);
    }
    // รอยขูดเก่า ๆ ของเพนกวินตัวก่อน
    for (let i = 0; i < side * 9; i++) {
      const [x, y, l] = [rnd() * size, rnd() * size, cell * (0.2 + rnd() * 0.8)];
      const flat = rnd() < 0.5;
      c.strokeStyle = `rgba(255,255,255,${0.12 + rnd() * 0.25})`;
      c.lineWidth = 1 + rnd() * 1.5;
      c.beginPath();
      c.moveTo(x, y);
      c.lineTo(flat ? x + l : x + l * 0.05, flat ? y + l * 0.05 : y + l);
      c.stroke();
    }
  }
  const t = new CanvasTexture(cv);
  t.colorSpace = SRGBColorSpace;
  t.anisotropy = 8;
  return t;
}

/** น้ำในหลุม ขอบเขียวใส กลางดำลึก */
export function waterTexture(): CanvasTexture {
  const cv = document.createElement("canvas");
  cv.width = cv.height = 256;
  const c = cv.getContext("2d");
  if (c) {
    const g = c.createRadialGradient(128, 140, 8, 128, 128, 128);
    g.addColorStop(0, "#020d18");
    g.addColorStop(0.55, "#04263c");
    g.addColorStop(0.82, "#0d5674");
    g.addColorStop(1, "#4fb3cc");
    c.fillStyle = g;
    c.fillRect(0, 0, 256, 256);
  }
  const t = new CanvasTexture(cv);
  t.colorSpace = SRGBColorSpace;
  return t;
}
