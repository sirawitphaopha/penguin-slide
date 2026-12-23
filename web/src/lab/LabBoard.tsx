// กระดานในหน้าเบื้องหลัง วาดตามเส้นเวลา
import { useEffect, useRef } from "react";
import { TILE } from "../lib/board";
import type { TraceFacts } from "../lib/brain";
import { center, drawFish, drawFloor, drawPenguin, drawTile } from "../lib/flat";
import { useWords } from "../lib/lang";
import type { Moment } from "./useTimeline";

const SIZE = 900;
/** วงใกล้สีอ่อน วงไกลสีเข้ม สีเดียวไล่น้ำหนัก */
export function waveColor(depth: number, deepest: number) {
  const k = deepest ? depth / deepest : 0;
  return `oklch(${0.8 - k * 0.42} 0.16 ${52 - k * 14})`;
}

const RANK = { rocks: 0, dangers: 1, search: 2, answer: 3 } as const;

function paint(c: CanvasRenderingContext2D, trace: TraceFacts, side: number, now: Moment) {
  const s = SIZE / side;
  const rank = RANK[now.phase];
  drawFloor(c, side, s);
  const rocks = rank > 0 ? trace.order.length : now.done;
  const dangers = rank > 1 ? trace.dangers.length : rank === 1 ? now.done : 0;
  // วาดจากแถวบนลงล่าง ของแถวหน้าจะได้บังแถวหลังถูกต้อง
  const shown = [...trace.order.slice(0, rocks), ...trace.dangers.slice(0, dangers)].sort((a, b) => a - b);
  for (const cell of shown) drawTile(c, trace.chosen.tiles[cell] ?? TILE.ice, cell, side, s);

  if (rank >= 2) {
    const upTo = rank > 2 ? Number.POSITIVE_INFINITY : now.done;
    const deepest = Math.max(1, ...trace.stops.filter((_, i) => i % 4 === 2));
    c.globalAlpha = rank > 2 ? 0.3 : 1;
    c.lineCap = "round";
    const seen = new Map<number, { depth: number; from: number }>();
    for (let i = 0; i < trace.stops.length; i += 4) {
      const [cell = 0, , depth = 0, from = 0] = trace.stops.slice(i, i + 4);
      if (depth <= upTo && !seen.has(cell)) seen.set(cell, { depth, from });
    }
    // เส้นทั้งหมดก่อน แล้วค่อยวางวงตัวเลขทับ ตัวเลขจะได้ไม่โดนขีด
    for (const [cell, { depth, from }] of seen) {
      c.strokeStyle = waveColor(depth, deepest);
      c.lineWidth = s * (depth === upTo ? 0.09 : 0.045);
      c.beginPath();
      c.moveTo(...center(from, side, s));
      c.lineTo(...center(cell, side, s));
      c.stroke();
    }
    c.font = `800 ${s * 0.24}px "Roboto Mono Variable", monospace`;
    c.textAlign = "center";
    c.textBaseline = "middle";
    for (const [cell, { depth }] of seen) {
      const [x, y] = center(cell, side, s);
      c.fillStyle = waveColor(depth, deepest);
      c.beginPath();
      c.arc(x, y, s * (depth === upTo ? 0.27 : 0.2), 0, 7);
      c.fill();
      c.fillStyle = depth / deepest > 0.45 ? "#fff" : "#12304a";
      c.fillText(String(depth), x, y + s * 0.02);
    }
    c.globalAlpha = 1;
  }
  let hero = trace.chosen.start;
  if (rank === 3) {
    c.strokeStyle = "#f8452c";
    c.lineWidth = s * 0.13;
    c.lineJoin = c.lineCap = "round";
    c.beginPath();
    for (let i = 0; i <= now.done; i++) {
      hero = trace.path[i * 2] ?? hero;
      c[i ? "lineTo" : "moveTo"](...center(hero, side, s));
    }
    c.stroke();
  }
  drawFish(c, ...center(trace.chosen.goal, side, s), s);
  drawPenguin(c, ...center(hero, side, s), s);
}

export function LabBoard({ trace, side, moment }: { trace: TraceFacts; side: number; moment: Moment }) {
  const t = useWords().lab;
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = ref.current?.getContext("2d");
    if (c) paint(c, trace, side, moment);
  }, [trace, side, moment]);
  return <canvas ref={ref} width={SIZE} height={SIZE} role="img" aria-label={t.board(trace.code)} />;
}
