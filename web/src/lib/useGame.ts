// เกมหนึ่งรอบ ถือวัตถุ Game ของ Rust ไว้ แล้วบอกฉากว่าต้องขยับอะไร
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { Game, readCode } from "../wasm/slide";
import { between, spot, TILE } from "./board";
import { ask, brainReady, type MapData } from "./brain";
import { cleanCode } from "./code";
import { play } from "./sound";

export type Motion = {
  kind: "rest" | "slide" | "bump";
  from: number;
  to: number;
  dir: number;
  /** เวลาเริ่มตาม performance.now */
  since: number;
  ms: number;
};
export type Ending = "win" | "sunk" | "hurt";
export type View = {
  map: MapData;
  level: number;
  side: number;
  tiles: Uint8Array;
  start: number;
  goal: number;
  best: number;
  at: number;
  hearts: number;
  presses: number;
  hints: number;
  score: number;
  canUndo: boolean;
  ending: Ending | null;
  /** รอยไถลที่ผ่านมา คู่ละสองช่อง */
  trail: [number, number][];
  /** ลูกศรใบ้ */
  tip: { dir: number; to: number; left: number } | null;
};
export type GameApi = ReturnType<typeof useGame>;

/** ซ้ายขวาของเสียงตามตำแหน่งบนกระดาน */
const panOf = (cell: number, side: number) => (spot(cell, side)[0] / side) * 1.2;
const calm = matchMedia("(prefers-reduced-motion: reduce)");
const ENDINGS: (Ending | null)[] = [null, "win", "sunk", "hurt"];

export function slideMs(from: number, to: number, side: number) {
  return calm.matches ? 1 : 150 + between(from, to, side).length * 62;
}

export function useGame() {
  const game = useRef<Game | null>(null);
  const motion = useRef<Motion>({ kind: "rest", from: 0, to: 0, dir: 2, since: 0, ms: 1 });
  const queued = useRef<number | null>(null);
  const spare = useRef(new Map<number, Promise<MapData | null>>());
  const [view, setView] = useState<View | null>(null);
  const [lost, setLost] = useState<string | null>(null);

  const show = useCallback((change: Partial<View> = {}) => {
    const g = game.current;
    if (!g) return;
    // อ่านค่าเดี๋ยวนี้ ไม่ใช่ตอนวาด · ท่าที่ต่อคิวไว้อาจกดไปแล้วก่อนวาด หัวใจจะโดนหักซ้ำ
    const now = {
      at: g.at,
      hearts: g.hearts,
      presses: g.presses,
      hints: g.hints,
      score: g.score,
      canUndo: g.canUndo,
      ...change,
    };
    setView((v) => (v ? { ...v, ...now } : v));
  }, []);

  const open = useCallback((map: MapData) => {
    const g = new Game(map.data);
    game.current?.free();
    game.current = g;
    queued.current = null;
    motion.current = { kind: "rest", from: g.start, to: g.start, dir: 2, since: performance.now(), ms: 1 };
    play("deal");
    setLost(null);
    setView({
      map,
      level: readCode(map.code)[0] ?? 0,
      side: g.side,
      tiles: g.tiles,
      start: g.start,
      goal: g.goal,
      best: g.best,
      at: g.at,
      hearts: g.hearts,
      presses: 0,
      hints: 0,
      score: 0,
      canUndo: false,
      ending: null,
      trail: [],
      tip: null,
    });
  }, []);

  /** สุ่มแมพใหม่ แล้วแอบเตรียมแผ่นถัดไปไว้ก่อน กดครั้งหน้าจะได้ไม่ต้องรอ */
  const deal = useCallback(
    async (level: number) => {
      const fresh = () => ask<"random">({ do: "random", level, method: 0, density: 0 });
      await brainReady;
      const map = await (spare.current.get(level) ?? fresh());
      spare.current.set(level, fresh());
      if (map) open(map);
      else setLost("none");
    },
    [open],
  );

  const openCode = useCallback(
    async (code: string) => {
      await brainReady;
      const got = cleanCode(code);
      if ("why" in got) return setLost(got.why);
      try {
        const map = await ask<"make">({ do: "make", code: got.code });
        if (map) return open(map);
        setLost("none");
      } catch (e) {
        setLost(e instanceof Error ? e.message : "unknown");
      }
    },
    [open],
  );

  const press = useCallback((dir: number) => {
    const g = game.current;
    if (!g || g.status !== 0) return;
    if (motion.current.kind === "slide") {
      queued.current = dir;
      return;
    }
    const from = g.at;
    const kind = g.press(dir);
    if (kind === 2) return;
    const since = performance.now();
    if (kind === 0) {
      motion.current = { kind: "bump", from, to: from, dir, since, ms: calm.matches ? 1 : 220 };
      play("stuck", { pan: panOf(from, g.side) });
      return;
    }
    motion.current = { kind: "slide", from, to: g.at, dir, since, ms: slideMs(from, g.at, g.side) };
    play("slide", { fit: motion.current.ms / 1000, pan: panOf(from, g.side), gain: 0.8 });
    // หัวใจบนแผงเปลี่ยนตอนโดนหนามจริง ไม่ใช่ตอนกด จึงไม่อ่านจาก g ตรงนี้
    setView((v) => (v ? { ...v, presses: g.presses, canUndo: false, tip: null } : v));
  }, []);

  /** ฉากเรียกตอนเพนกวินผ่านหนาม หัวใจลดตรงจังหวะที่โดน */
  const sting = useCallback(() => {
    play("sting");
    setView((v) => (v ? { ...v, hearts: Math.max(0, v.hearts - 1) } : v));
  }, []);

  /** ฉากเรียกตอนไถลจบ */
  const land = useCallback(() => {
    const g = game.current;
    const m = motion.current;
    if (!g || m.kind === "rest") return;
    motion.current = { ...m, kind: "rest", since: performance.now() };
    if (m.kind === "slide") {
      setView((v) => (v ? { ...v, trail: [...v.trail, [m.from, m.to] as [number, number]].slice(-16) } : v));
      const ending = ENDINGS[g.status] ?? null;
      const pan = panOf(m.to, g.side);
      if (ending === "sunk") play("splash", { pan });
      else {
        // ไถลมาไกลชนแรงกว่า
        play("thud", { pan, gain: Math.min(1, 0.4 + between(m.from, m.to, g.side).length * 0.09) });
        if (ending === "win") play("win", { after: 0.05 });
        if (ending === "hurt") play("faint", { after: 0.15 });
      }
      show({ ending });
    }
    const after = queued.current;
    queued.current = null;
    if (after !== null && g.status === 0) press(after);
  }, [press, show]);

  const settle = useCallback(() => {
    const at = game.current?.at ?? 0;
    motion.current = { ...motion.current, kind: "rest", from: at, to: at, since: performance.now() };
    queued.current = null;
  }, []);

  const undo = useCallback(() => {
    if (motion.current.kind === "slide" || !game.current?.undo()) return;
    play("undo");
    settle();
    setView((v) => (v ? { ...v, trail: v.trail.slice(0, -1) } : v));
    show({ ending: null, tip: null });
  }, [settle, show]);

  const restart = useCallback(() => {
    if (motion.current.kind === "slide" || !game.current) return;
    game.current.restart();
    play("undo");
    settle();
    show({ ending: null, tip: null, trail: [] });
  }, [settle, show]);

  const hint = useCallback(() => {
    const g = game.current;
    if (!g || motion.current.kind === "slide") return;
    const dir = g.hint();
    play(dir === undefined ? "wrong" : "hint");
    if (dir !== undefined) show({ tip: { dir, to: g.peek(dir), left: g.left ?? 0 } });
  }, [show]);

  useEffect(() => () => game.current?.free(), []);

  return useMemo(
    () => ({ view, lost, motion, deal, openCode, open, press, sting, land, undo, restart, hint }),
    [view, lost, deal, openCode, open, press, sting, land, undo, restart, hint],
  );
}

/** ช่องหนามที่อยู่บนทางไถลนี้ */
export function spikesOn(view: View, m: Motion): number[] {
  return between(m.from, m.to, view.side).filter((c) => view.tiles[c] === TILE.spikes);
}
