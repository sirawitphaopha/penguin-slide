// เธรดแยกสำหรับงานหนักของสมอง Rust สุ่มด่าน ปั้นโมเดล ไล่ขั้นตอน ภาพบนจอจะได้ไม่กระตุก
import init, {
  type BoardView,
  cue,
  ground,
  makeLevel,
  type Shape,
  sculpt,
  song,
  survey,
  Trace,
  wind,
  writeCode,
} from "../wasm/slide";
import type { Ask, BoardFacts, MeshData, TraceFacts } from "./brain";

const ready = init();
const post = (id: number, ok: boolean, value: unknown, move: Transferable[] = []) =>
  self.postMessage({ id, ok, value }, { transfer: move });

function meshOf(shape: Shape): MeshData {
  const mesh = {
    positions: shape.positions,
    normals: shape.normals,
    colors: shape.colors,
    indices: shape.indices,
  } as MeshData;
  shape.free();
  return mesh;
}

function factsOf(view: BoardView): BoardFacts {
  const { tiles, start, goal, reject, best, decoys, stops, charm } = view;
  const facts = { tiles, start, goal, reject, best, decoys, stops, charm };
  view.free();
  return facts;
}

/** สุ่มเมล็ดใหม่ไปเรื่อย ๆ จนได้รหัสที่ทำด่านได้ */
function randomMap(level: number, method: number, density: number) {
  for (let i = 0; i < 40; i++) {
    const seed = crypto.getRandomValues(new Uint32Array(1))[0] ?? 0;
    const code = writeCode(level, method, density, seed);
    const data = makeLevel(code);
    if (data) return { code, data };
  }
  return null;
}

function traceOf(code: string): TraceFacts {
  const t = new Trace(code);
  const facts = {
    code,
    method: t.method,
    tried: t.tried,
    rejected: [...t.rejected],
    order: [...t.order],
    dangers: [...t.dangers],
    stops: [...t.stops],
    path: [...t.path],
    chosen: factsOf(t.chosen),
    runnersUp: t.runnersUp.map(factsOf),
    thrown: t.thrown.map(factsOf),
  };
  t.free();
  return facts;
}

self.onmessage = async (event: MessageEvent<{ id: number; ask: Ask }>) => {
  const { id, ask } = event.data;
  try {
    await ready;
    switch (ask.do) {
      case "random":
        return post(id, true, randomMap(ask.level, ask.method, ask.density));
      case "make": {
        const data = makeLevel(ask.code);
        return post(id, true, data ? { code: ask.code, data } : null);
      }
      case "trace":
        return post(id, true, traceOf(ask.code));
      case "survey":
        return post(id, true, [...survey(ask.level, ask.method, ask.runs, ask.seed)]);
      case "sound": {
        const s = ask.what === "song" ? song() : ask.what === "wind" ? wind() : cue(ask.what, ask.variant);
        if (!s) throw new Error("no such sound");
        const clip = { left: s.left, right: s.right, rate: s.rate };
        s.free();
        return post(id, true, clip, [clip.left.buffer, clip.right.buffer]);
      }
      case "sculpt":
      case "ground": {
        const shape = ask.do === "ground" ? ground(ask.side) : sculpt(ask.part, ask.variant);
        if (!shape) throw new Error("no such part");
        const m = meshOf(shape);
        return post(id, true, m, [m.positions.buffer, m.normals.buffer, m.colors.buffer, m.indices.buffer]);
      }
    }
  } catch (e) {
    post(id, false, e instanceof Error ? e.message : String(e));
  }
};
