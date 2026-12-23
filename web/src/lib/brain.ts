// ประตูไปหาสมอง Rust ในเธรดแยก
import init from "../wasm/slide";

export type Ask =
  | { do: "random"; level: number; method: number; density: number }
  | { do: "make"; code: string }
  | { do: "trace"; code: string }
  | { do: "survey"; level: number; method: number; runs: number; seed: number }
  | { do: "sculpt"; part: number; variant: number }
  | { do: "ground"; side: number }
  | { do: "sound"; what: number | "song" | "wind"; variant: number };

/** แมพหนึ่งแผ่น รหัสกับตัวเลขที่ส่งให้เกม */
export type MapData = { code: string; data: Uint32Array };
export type MeshData = {
  positions: Float32Array<ArrayBuffer>;
  normals: Float32Array<ArrayBuffer>;
  colors: Float32Array<ArrayBuffer>;
  indices: Uint32Array<ArrayBuffer>;
};
export type ClipData = { left: Float32Array<ArrayBuffer>; right: Float32Array<ArrayBuffer>; rate: number };
export type BoardFacts = {
  tiles: Uint8Array;
  start: number;
  goal: number;
  /** เหตุผลที่ถูกคัดทิ้ง 255 คือผ่าน */
  reject: number;
  best: number;
  decoys: number;
  stops: number;
  charm: number;
};
export type TraceFacts = {
  code: string;
  method: number;
  tried: number;
  rejected: number[];
  order: number[];
  dangers: number[];
  /** ชุดละสี่เลข ช่อง หัวใจ วงที่ มาจากช่อง */
  stops: number[];
  /** ชุดละสองเลข ช่อง หัวใจ */
  path: number[];
  chosen: BoardFacts;
  runnersUp: BoardFacts[];
  thrown: BoardFacts[];
};

type Answers = {
  random: MapData | null;
  make: MapData | null;
  trace: TraceFacts;
  survey: number[];
  sculpt: MeshData;
  ground: MeshData;
  sound: ClipData;
};
type Waiting = { done: (value: unknown) => void; fail: (why: Error) => void };

const waiting = new Map<number, Waiting>();
let next = 0;

function hire(): Worker {
  const worker = new Worker(new URL("./brain.worker.ts", import.meta.url), { type: "module" });
  worker.onmessage = (event: MessageEvent<{ id: number; ok: boolean; value: unknown }>) => {
    const { id, ok, value } = event.data;
    const who = waiting.get(id);
    waiting.delete(id);
    if (ok) who?.done(value);
    else who?.fail(new Error(String(value)));
  };
  return worker;
}

/** คิดด่านอยู่คนเดียว ไม่ต้องต่อคิวหลังงานปั้นโมเดล */
const thinker = hire();
/** ช่างปั้น ทำงานพร้อมกันหลายคนตามจำนวนแกนของเครื่อง */
const carvers = Array.from({ length: Math.min(4, Math.max(1, (navigator.hardwareConcurrency || 2) - 2)) }, hire);

export function ask<K extends Ask["do"]>(question: Extract<Ask, { do: K }>): Promise<Answers[K]> {
  return new Promise((done, fail) => {
    const id = next++;
    waiting.set(id, { done: done as Waiting["done"], fail });
    const carving = question.do === "sculpt" || question.do === "ground" || question.do === "sound";
    const worker = (carving && carvers[id % carvers.length]) || thinker;
    worker.postMessage({ id, ask: question });
  });
}

/** สมองอีกชุดบนเธรดหลัก ใช้ตอนกดปุ่ม ต้องตอบทันทีไม่รอข้ามเธรด */
export const brainReady = init();
