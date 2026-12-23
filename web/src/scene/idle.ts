// ท่ายืนรอของเพนกวิน เลือกท่าเองไม่ซ้ำท่าเดิมติดกัน เริ่มแมพใหม่โบกมือทักก่อนเสมอ

/** ค่าที่บวกเพิ่มจากท่ายืนปกติ มุมเป็นเรเดียน ระยะเป็นช่อง */
export type Extra = {
  /** หมุนทั้งตัว */
  yaw: number;
  /** หันเฉพาะหัว */
  twist: number;
  /** เอียงคอ */
  tilt: number;
  /** ยกครีบขวากับซ้าย */
  right: number;
  left: number;
  /** ลอยจากพื้น */
  hop: number;
  /** โยกตัวซ้ายขวา */
  sway: number;
  /** ซอยเท้า บวกคือเท้าขวายก ลบคือเท้าซ้ายยก */
  step: number;
  /** หันทั้งตัวหาคนเล่นแค่ไหน 0 ถึง 1 */
  greet: number;
  /** สบตาคนเล่นแค่ไหน 0 ถึง 1 ปกติเหลือบมองครึ่งหนึ่ง */
  gaze: number;
};
const STILL: Extra = { yaw: 0, twist: 0, tilt: 0, right: 0, left: 0, hop: 0, sway: 0, step: 0, greet: 0, gaze: 0.55 };

const TAU = Math.PI * 2;
const { sin, abs, min, max } = Math;
/** ค่อย ๆ เข้าท่าแล้วค่อย ๆ ออก `edge` คือสัดส่วนเวลาที่ใช้เข้าและออก */
const swell = (k: number, edge = 0.18) => {
  const t = min(1, max(0, min(k, 1 - k) / edge));
  return t * t * (3 - 2 * t);
};
const glide = (k: number) => k * k * (3 - 2 * k);

type Act = { name: string; secs: number; pose: (k: number, t: number) => Partial<Extra> };

const WAVE: Act = {
  name: "wave",
  secs: 2.6,
  pose: (k, t) => {
    const on = swell(k);
    return {
      greet: on,
      gaze: 0.55 + on * 0.45,
      right: on * (2.25 + sin(t * 13) * 0.42),
      left: on * 0.25,
      tilt: on * (-0.2 + sin(t * 6.5) * 0.05),
      sway: on * sin(t * 6.5) * 0.045,
      hop: on * abs(sin(t * 6.5)) * 0.035,
    };
  },
};
const ACTS: Act[] = [
  WAVE,
  {
    // หันมองซ้าย ค้างไว้ แล้วหันมองขวา
    name: "look",
    secs: 3.4,
    pose: (k) => {
      const side = k < 0.5 ? 1 : -1;
      const on = swell((k * 2) % 1, 0.3);
      return { twist: side * on * 0.95, tilt: side * on * 0.1, yaw: side * on * 0.12, gaze: 0.55 * (1 - on) };
    },
  },
  {
    // เงยหน้าสบตาคนเล่น เอียงคอสงสัยไปทีละข้าง
    name: "gaze",
    secs: 3.6,
    pose: (k) => {
      const on = swell(k, 0.14);
      const side = k < 0.55 ? 1 : -1;
      const bend = swell(k < 0.55 ? k / 0.55 : (k - 0.55) / 0.45, 0.3);
      return { greet: on, gaze: 0.55 + on * 0.45, tilt: side * bend * 0.34, sway: -side * bend * 0.04 };
    },
  },
  {
    // ซอยเท้าหมุนรอบตัวหนึ่งรอบ
    name: "spin",
    secs: 2.2,
    pose: (k, t) => {
      const on = swell(k, 0.1);
      return {
        yaw: glide(k) * TAU,
        step: on * sin(t * 17),
        sway: on * sin(t * 17) * 0.07,
        right: on * 0.75,
        left: on * 0.75,
        hop: on * abs(sin(t * 17)) * 0.02,
      };
    },
  },
  {
    // โยกตัวอยู่กับที่เหมือนฟังเพลง
    name: "waddle",
    secs: 3.0,
    pose: (k, t) => {
      const [on, beat] = [swell(k), sin(t * 7.5)];
      return {
        sway: on * beat * 0.13,
        tilt: -on * beat * 0.14,
        step: on * beat,
        right: on * (0.35 + max(0, beat) * 0.35),
        left: on * (0.35 + max(0, -beat) * 0.35),
      };
    },
  },
  {
    // สะบัดหิมะออกจากตัว
    name: "shake",
    secs: 1.3,
    pose: (k, t) => {
      const on = swell(k, 0.25);
      return {
        twist: on * sin(t * 34) * 0.5,
        yaw: on * sin(t * 34 - 0.9) * 0.16,
        right: on * (0.9 + sin(t * 40) * 0.3),
        left: on * (0.9 + sin(t * 40 + 1) * 0.3),
      };
    },
  },
  {
    // กางครีบสองข้างกระโดดเรียก
    name: "cheer",
    secs: 2.0,
    pose: (k, t) => {
      const on = swell(k);
      return {
        greet: on,
        gaze: 0.55 + on * 0.45,
        right: on * (1.7 + sin(t * 15) * 0.35),
        left: on * (1.7 + sin(t * 15) * 0.35),
        hop: on * abs(sin(t * 7.5)) * 0.13,
      };
    },
  },
];

const calm = matchMedia("(prefers-reduced-motion: reduce)");

/** เริ่มท่าไหน ให้คนข้างนอกใส่เสียง */
export type OnAct = (name: string) => void;

export class Idler {
  constructor(private readonly onAct: OnAct) {}

  private act: Act | null = null;
  private from = 0;
  private last = "";
  private greeted = false;
  private wait = 0.7;
  private rested: number | null = null;

  /** มีเรื่องอื่นต้องทำ เช่นกำลังไถลหรือจบด่าน เลิกท่าทันที */
  stop() {
    this.act = null;
    this.rested = null;
    this.wait = 1.1;
  }

  /** ท่าของวินาที `t` */
  pose(t: number): Extra {
    if (calm.matches) return STILL;
    this.rested ??= t;
    if (!this.act) {
      if (t - this.rested < this.wait) return STILL;
      const pool = ACTS.filter((a) => a.name !== this.last);
      this.act = this.greeted ? (pool[Math.floor(Math.random() * pool.length)] ?? WAVE) : WAVE;
      this.greeted = true;
      this.last = this.act.name;
      this.from = t;
      this.onAct(this.act.name);
    }
    const k = (t - this.from) / this.act.secs;
    if (k >= 1) {
      this.act = null;
      this.rested = t;
      this.wait = 0.7 + Math.random() * 1.6;
      return STILL;
    }
    return { ...STILL, ...this.act.pose(k, t - this.from) };
  }
}
