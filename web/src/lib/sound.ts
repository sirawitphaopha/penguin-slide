// เล่นเพลงกับเสียงประกอบ ตัวเสียงสังเคราะห์จาก Rust ทั้งหมด ไฟล์นี้แค่เปิดปิดและปรับดังเบา
import { useSyncExternalStore } from "react";
import { ask, type ClipData } from "./brain";

/** ชื่อเสียงเรียงตาม Cue::ALL ใน Rust ห้ามสลับ */
const CUES = [
  "press",
  "hover",
  "slide",
  "thud",
  "stuck",
  "sting",
  "splash",
  "faint",
  "win",
  "clack",
  "hint",
  "undo",
  "deal",
  "sheet",
  "stamp",
  "tear",
  "copy",
  "wrong",
  "hello",
  "ruffle",
  "patter",
  "rock",
  "danger",
  "ping",
] as const;
export type CueName = (typeof CUES)[number];
/** เสียงที่ได้ยินบ่อย ทำไว้หลายแบบสลับกัน · ping ไล่ระดับเสียงตามวงที่ไล่ถึง */
const KINDS: Partial<Record<CueName, number>> = {
  press: 3,
  hover: 3,
  slide: 3,
  thud: 4,
  stuck: 2,
  sting: 2,
  clack: 3,
  hello: 4,
  patter: 4,
  rock: 5,
  danger: 2,
  ping: 21,
};

export type Volumes = { music: number; effects: number };
const KEY = "penguin-slide-sound";
const FIRST: Volumes = { music: 0.55, effects: 0.75 };

function load(): Volumes {
  try {
    const raw = JSON.parse(localStorage.getItem(KEY) ?? "{}") as Partial<Volumes>;
    const read = (v: unknown, or: number) => (typeof v === "number" && v >= 0 && v <= 1 ? v : or);
    return { music: read(raw.music, FIRST.music), effects: read(raw.effects, FIRST.effects) };
  } catch {
    return FIRST;
  }
}

type Rig = { ctx: AudioContext; music: GainNode; effects: GainNode; wind: GainNode };
let rig: Rig | null = null;
let volumes = load();
let before: Volumes | null = null;
const listeners = new Set<() => void>();
const clips = new Map<string, Promise<ClipData>>();
const buffers = new Map<string, AudioBuffer>();
/** ชื่อเสียงที่ส่งเข้าลำโพงแล้ว ตัวตรวจอ่านจากตรงนี้ */
const heard: string[] = [];
/** หูฟังดังแบบกำลังสอง เลื่อนครึ่งทางจะได้ยินครึ่งหนึ่งจริง */
const loud = (v: number) => v * v;

let openGate = () => {};
const gate = new Promise<void>((open) => {
  openGate = open;
});
/** เรียกเมื่อกระดานขึ้นแล้ว · ทำเสียงใช้เวลาหลายวินาที ห้ามแซงคิวปั้นโมเดล ไม่งั้นคนเล่นรอหน้าว่าง */
export const boardIsUp = () => openGate();

const fetchClip = (name: CueName | "song" | "wind", variant = 0) => {
  const id = `${name}${variant}`;
  let clip = clips.get(id);
  if (!clip) {
    const what = name === "song" || name === "wind" ? name : CUES.indexOf(name);
    clip = gate.then(() => ask<"sound">({ do: "sound", what, variant }));
    clips.set(id, clip);
  }
  return clip;
};

async function bufferOf(ctx: AudioContext, name: CueName | "song" | "wind", variant = 0) {
  const { left, right, rate } = await fetchClip(name, variant);
  const b = ctx.createBuffer(2, left.length, rate);
  b.copyToChannel(left, 0);
  b.copyToChannel(right, 1);
  buffers.set(`${name}${variant}`, b);
  return b;
}

async function loop(name: "song" | "wind", into: GainNode, fade: number) {
  const c = into.context as AudioContext;
  const source = c.createBufferSource();
  source.buffer = await bufferOf(c, name);
  source.loop = true;
  const rise = c.createGain();
  rise.gain.setValueAtTime(0, c.currentTime);
  rise.gain.linearRampToValueAtTime(1, c.currentTime + fade);
  source.connect(rise).connect(into);
  source.start();
}

/** เบราว์เซอร์ให้มีเสียงได้หลังคนเล่นกดอะไรสักครั้ง */
function wake() {
  if (rig) {
    if (rig.ctx.state === "suspended" && !document.hidden) void rig.ctx.resume();
    return;
  }
  const ctx = new AudioContext();
  // กันเสียงดังซ้อนกันจนแตก
  const limit = ctx.createDynamicsCompressor();
  limit.threshold.value = -9;
  limit.ratio.value = 6;
  limit.connect(ctx.destination);
  const bus = (value: number) => {
    const g = ctx.createGain();
    g.gain.value = value;
    g.connect(limit);
    return g;
  };
  rig = { ctx, music: bus(loud(volumes.music)), effects: bus(loud(volumes.effects)), wind: ctx.createGain() };
  rig.wind.gain.value = 0;
  rig.wind.connect(rig.effects);
  void (async () => {
    for (const name of CUES) {
      for (let v = 0; v < (KINDS[name] ?? 1); v++) void bufferOf(ctx, name, v);
    }
    if (rig) void loop("song", rig.music, 3);
    if (rig) void loop("wind", rig.wind, 2);
  })();
}

/** เรียกครั้งเดียวตอนเปิดเกม */
export function startSound() {
  // ให้ช่างสังเคราะห์ไว้ก่อน พอคนเล่นกดครั้งแรกจะได้มีเสียงเลย
  for (const name of CUES) for (let v = 0; v < (KINDS[name] ?? 1); v++) void fetchClip(name, v);
  void fetchClip("song");
  void fetchClip("wind");
  for (const ev of ["pointerdown", "keydown", "touchend"]) addEventListener(ev, wake, { capture: true, passive: true });
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) void rig?.ctx.suspend();
    else void rig?.ctx.resume();
  });
  // ปุ่มทุกปุ่มทั้งเว็บมีเสียงเองจากตรงนี้ ปุ่มที่มีเสียงเฉพาะใส่ data-cue ปุ่มที่งานข้างในมีเสียงอยู่แล้วใส่ data-cue="none"
  document.addEventListener(
    "click",
    (e) => {
      const b = (e.target as Element).closest?.("button");
      if (!b) return;
      const name = b.getAttribute("aria-disabled") ? "wrong" : (b.dataset.cue ?? "press");
      if (name !== "none") play(name as CueName);
    },
    true,
  );
  document.addEventListener("pointerover", (e) => {
    if (e.pointerType !== "mouse") return;
    const b = (e.target as Element).closest?.("button");
    if (b && !b.contains(e.relatedTarget as Node | null) && !b.getAttribute("aria-disabled")) play("hover");
  });
}

export type PlayOptions = {
  variant?: number;
  /** -1 ซ้ายสุด 1 ขวาสุด */
  pan?: number;
  gain?: number;
  /** ให้จบพอดีเวลานี้ หน่วยวินาที */
  fit?: number;
  /** รอกี่วินาทีก่อนเล่น */
  after?: number;
};

/** เล่นเสียงหนึ่งเสียง · เสียงพังห้ามพาเกมพัง */
export function play(name: CueName, options: PlayOptions = {}) {
  try {
    sound(name, options);
  } catch (e) {
    console.warn("เล่นเสียงไม่สำเร็จ", name, e);
  }
}

function sound(name: CueName, { variant, pan = 0, gain = 1, fit, after = 0 }: PlayOptions) {
  if (!rig || rig.ctx.state !== "running" || volumes.effects === 0) return;
  const kinds = KINDS[name] ?? 1;
  const pick = variant === undefined ? Math.floor(Math.random() * kinds) : Math.min(kinds - 1, Math.max(0, variant));
  const buffer = buffers.get(`${name}${pick}`);
  if (!buffer) return;
  const { ctx, effects } = rig;
  const at = ctx.currentTime + after;
  const source = ctx.createBufferSource();
  source.buffer = buffer;
  const g = ctx.createGain();
  g.gain.setValueAtTime(gain, at);
  if (fit) {
    // ไม่เร่งเสียงให้สั้นลง เร่งแล้วเสียงแหลมและสาก ใช้การจางแทน ส่วนเสียงไหลลงช้า ๆ คือความรู้สึกลื่น
    source.playbackRate.setValueAtTime(1.12, at);
    source.playbackRate.exponentialRampToValueAtTime(0.84, at + fit);
    g.gain.setValueAtTime(gain, at + fit * 0.7);
    g.gain.linearRampToValueAtTime(0, at + fit + 0.14);
  }
  const side = ctx.createStereoPanner();
  side.pan.value = Math.min(1, Math.max(-1, pan));
  source.connect(g).connect(side).connect(effects);
  source.start(at);
  if (fit) source.stop(at + fit + 0.16);
  heard.push(name);
}

/** ลมดังตามหิมะ 0 ถึง 1 */
export function blow(snow: number) {
  if (rig) rig.wind.gain.setTargetAtTime(0.03 + snow * 0.2, rig.ctx.currentTime, 0.8);
}

export function setVolumes(change: Partial<Volumes>) {
  volumes = { ...volumes, ...change };
  if (rig) {
    rig.music.gain.setTargetAtTime(loud(volumes.music), rig.ctx.currentTime, 0.05);
    rig.effects.gain.setTargetAtTime(loud(volumes.effects), rig.ctx.currentTime, 0.05);
  }
  try {
    localStorage.setItem(KEY, JSON.stringify(volumes));
  } catch {
    // เบราว์เซอร์ไม่ให้เก็บ ใช้ค่านี้ได้จนปิดหน้า
  }
  for (const tell of listeners) tell();
}

/** ปิดเสียงทั้งหมด กดอีกครั้งกลับมาเท่าเดิม */
export function toggleMute() {
  if (volumes.music || volumes.effects) {
    before = volumes;
    setVolumes({ music: 0, effects: 0 });
  } else setVolumes(before ?? FIRST);
}

export function useVolumes(): Volumes {
  return useSyncExternalStore(
    (tell) => {
      listeners.add(tell);
      return () => listeners.delete(tell);
    },
    () => volumes,
  );
}

/** ไว้ตรวจว่าเสียงออกจริงไหม */
export const soundState = () => ({
  state: rig?.ctx.state ?? "none",
  ready: buffers.size,
  wind: rig?.wind.gain.value ?? 0,
  heard: [...heard],
});

// ช่องให้ตัวตรวจอ่านจากหน้าเว็บ
Object.assign(window, { __sound: soundState });
