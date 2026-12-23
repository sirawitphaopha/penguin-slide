// วาดกระดานแบบมองจากข้างบนตรง ๆ ใช้ในภาพย่อและหน้าเบื้องหลัง
import { type Plan, TILE } from "./board";

type C = CanvasRenderingContext2D;
const TAU = Math.PI * 2;
const pick = (n: number, k: number) => {
  const s = Math.sin(n * 127.1 + k * 311.7) * 43758.5453;
  return s - Math.floor(s);
};

function oval(c: C, x: number, y: number, rx: number, ry: number, fill: string, turn = 0) {
  c.fillStyle = fill;
  c.beginPath();
  c.ellipse(x, y, rx, ry, turn, 0, TAU);
  c.fill();
}
function lump(c: C, x: number, y: number, r: number, seed: number, flat: number, fill: string) {
  c.fillStyle = fill;
  c.beginPath();
  for (let i = 0; i < 9; i++) {
    const a = (i / 9) * TAU;
    const k = r * (0.88 + pick(seed, i) * 0.2);
    c[i ? "lineTo" : "moveTo"](x + Math.cos(a) * k, y + Math.sin(a) * k * flat);
  }
  c.closePath();
  c.fill();
}

export function drawRock(c: C, x: number, y: number, s: number, seed: number) {
  oval(c, x, y + s * 0.3, s * 0.42, s * 0.15, "#2855784d");
  lump(c, x, y + s * 0.03, s * 0.43, seed, 0.9, "#4f6478");
  lump(c, x - s * 0.04, y - s * 0.02, s * 0.35, seed + 9, 0.84, "#74899b");
  lump(c, x - s * 0.01, y - s * 0.17, s * 0.31, seed + 5, 0.56, "#ffffff");
}
export function drawSpikes(c: C, x: number, y: number, s: number) {
  oval(c, x, y + s * 0.26, s * 0.4, s * 0.13, "#ffffff");
  for (const [dx, h, w] of [
    [-0.25, 0.4, 0.12],
    [0.25, 0.42, 0.12],
    [-0.1, 0.6, 0.13],
    [0.12, 0.66, 0.14],
  ] as const) {
    const [bx, by] = [x + dx * s, y + s * 0.28];
    c.fillStyle = "#58b9de";
    c.beginPath();
    c.moveTo(bx - w * s, by);
    c.lineTo(bx + dx * s * 0.35, by - h * s);
    c.lineTo(bx + w * s, by);
    c.fill();
    c.fillStyle = "#f8452c";
    c.beginPath();
    c.moveTo(bx - w * s * 0.42 + dx * s * 0.2, by - h * s * 0.58);
    c.lineTo(bx + dx * s * 0.35, by - h * s);
    c.lineTo(bx + w * s * 0.42 + dx * s * 0.2, by - h * s * 0.58);
    c.fill();
  }
}
export function drawHole(c: C, x: number, y: number, s: number) {
  lump(c, x, y, s * 0.46, x + y, 0.94, "#ffffff");
  oval(c, x, y, s * 0.36, s * 0.34, "#2b8fb0");
  oval(c, x, y + s * 0.03, s * 0.3, s * 0.27, "#05293f");
}
export function drawFish(c: C, x: number, y: number, s: number) {
  oval(c, x, y + s * 0.24, s * 0.38, s * 0.14, "#ffffff");
  c.save();
  c.translate(x, y - s * 0.03);
  c.rotate(-0.3);
  c.fillStyle = "#e8611a";
  c.beginPath();
  c.moveTo(-s * 0.15, 0);
  c.lineTo(-s * 0.4, -s * 0.18);
  c.lineTo(-s * 0.33, s * 0.17);
  c.fill();
  oval(c, s * 0.04, 0, s * 0.29, s * 0.18, "#ff9a2e");
  oval(c, s * 0.02, s * 0.07, s * 0.21, s * 0.07, "#ffd9a8");
  oval(c, s * 0.19, -s * 0.04, s * 0.04, s * 0.04, "#12304a");
  c.restore();
}
export function drawPenguin(c: C, x: number, y: number, s: number) {
  oval(c, x, y + s * 0.36, s * 0.28, s * 0.09, "#1e4b6e59");
  for (const k of [-1, 1]) {
    oval(c, x + k * s * 0.12, y + s * 0.35, s * 0.11, s * 0.055, "#f58a1f");
    oval(c, x + k * s * 0.27, y + s * 0.08, s * 0.075, s * 0.2, "#14202f", -k * 0.35);
  }
  oval(c, x, y - s * 0.02, s * 0.27, s * 0.37, "#22334a");
  oval(c, x, y + s * 0.1, s * 0.19, s * 0.23, "#ffffff");
  for (const k of [-1, 1]) {
    oval(c, x + k * s * 0.085, y - s * 0.17, s * 0.1, s * 0.105, "#ffffff");
    oval(c, x + k * s * 0.07, y - s * 0.16, s * 0.04, s * 0.047, "#0b0e14");
  }
  c.fillStyle = "#e03127";
  c.fillRect(x - s * 0.2, y + s * 0.02, s * 0.4, s * 0.075);
  c.fillStyle = "#f58a1f";
  c.beginPath();
  c.moveTo(x - s * 0.07, y - s * 0.1);
  c.lineTo(x + s * 0.07, y - s * 0.1);
  c.lineTo(x, y - s * 0.01);
  c.fill();
}

/** กลางช่องบนภาพ */
export function center(cell: number, side: number, s: number): [number, number] {
  return [((cell % side) + 0.5) * s, (Math.floor(cell / side) + 0.5) * s];
}

export function drawFloor(c: C, side: number, s: number) {
  for (let i = 0; i < side * side; i++) {
    const [col, row] = [i % side, Math.floor(i / side)];
    c.fillStyle = (col + row) % 2 ? "#b5e0f1" : "#cdeefa";
    c.fillRect(col * s, row * s, s + 0.5, s + 0.5);
  }
}
export function drawTile(c: C, tile: number, cell: number, side: number, s: number) {
  const [x, y] = center(cell, side, s);
  if (tile === TILE.rock) drawRock(c, x, y, s, cell);
  else if (tile === TILE.spikes) drawSpikes(c, x, y, s);
  else if (tile === TILE.hole) drawHole(c, x, y, s);
}

export function drawPlan(c: C, plan: Plan, size: number) {
  const s = size / plan.side;
  drawFloor(c, plan.side, s);
  plan.tiles.forEach((t, cell) => drawTile(c, t, cell, plan.side, s));
  drawFish(c, ...center(plan.goal, plan.side, s), s);
  drawPenguin(c, ...center(plan.start, plan.side, s), s);
}
