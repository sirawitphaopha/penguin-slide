// แมพที่เก็บไว้ในเครื่องนี้
import { useSyncExternalStore } from "react";
import type { MapData } from "./brain";

export type SavedMap = { code: string; data: number[]; at: number };
const KEY = "penguin-slide-maps";

/** ตัวเลขวาดเป็นกระดานได้ไหม ขนาดเพี้ยนใบเดียวทำหน้าแมพล้มทั้งหน้า */
function isBoard(data: unknown): boolean {
  if (!Array.isArray(data) || data.length < 5) return false;
  const [side] = data;
  if (!Number.isInteger(side) || side < 3 || side > 32) return false;
  return data.every((n) => Number.isInteger(n) && n >= 0 && n < side * side);
}

function load(): SavedMap[] {
  try {
    const raw: unknown = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    if (!Array.isArray(raw)) return [];
    return raw.filter((m): m is SavedMap => typeof m?.code === "string" && typeof m.at === "number" && isBoard(m.data));
  } catch {
    return [];
  }
}

let maps = load();
const listeners = new Set<() => void>();

/** คืน `false` เมื่อเบราว์เซอร์ไม่ยอมให้เก็บ หน้าจอต้องบอกคนเล่น */
function write(next: SavedMap[]): boolean {
  try {
    localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    return false;
  }
  maps = next;
  for (const tell of listeners) tell();
  return true;
}

addEventListener("storage", (e) => {
  if (e.key !== KEY) return;
  maps = load();
  for (const tell of listeners) tell();
});

export function useSaved(): SavedMap[] {
  return useSyncExternalStore(
    (tell) => {
      listeners.add(tell);
      return () => listeners.delete(tell);
    },
    () => maps,
  );
}

export function keep(map: MapData): boolean {
  // อ่านของล่าสุดก่อนเขียน หน้าต่างอื่นอาจเพิ่งเก็บแมพไว้
  const now = load().filter((m) => m.code !== map.code);
  return write([{ code: map.code, data: [...map.data], at: Date.now() }, ...now]);
}

export function drop(code: string): boolean {
  return write(load().filter((m) => m.code !== code));
}
