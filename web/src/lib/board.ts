// คำนวณตำแหน่งบนกระดาน ไม่ใช่กติกา กติกาอยู่ใน Rust
export const TILE = { ice: 0, rock: 1, spikes: 2, hole: 3 } as const;

/** ตำแหน่งกลางช่องในฉากสามมิติ */
export function spot(cell: number, side: number): [number, number] {
  return [(cell % side) - (side - 1) / 2, Math.floor(cell / side) - (side - 1) / 2];
}

/** ช่องที่ผ่านระหว่างสองจุดบนแถวหรือคอลัมน์เดียวกัน ไม่รวมต้นทาง */
export function between(from: number, to: number, side: number): number[] {
  if (from === to) return [];
  const sameRow = Math.floor(from / side) === Math.floor(to / side);
  const step = Math.sign(to - from) * (sameRow ? 1 : side);
  const out: number[] = [];
  for (let c = from + step; c !== to; c += step) out.push(c);
  out.push(to);
  return out;
}

export type Plan = { side: number; tiles: Uint8Array; start: number; goal: number };

/** อ่านแมพที่ย่อไว้เป็นกระดาน ใช้วาดภาพย่อ */
export function unpack(data: ArrayLike<number>): Plan {
  const [side = 7, start = 0, goal = 0, rocks = 0, spikes = 0] = Array.from(data).slice(0, 5);
  const tiles = new Uint8Array(side * side);
  const cells = Array.from(data).slice(5);
  cells.forEach((cell, i) => {
    tiles[cell] = i < rocks ? TILE.rock : i < rocks + spikes ? TILE.spikes : TILE.hole;
  });
  return { side, tiles, start, goal };
}
