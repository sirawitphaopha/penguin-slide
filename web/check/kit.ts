// มือและตาของตัวตรวจ เปิดเกมในกรอบขนาดจริง กดตรงจุดที่ตาเห็น แล้ววัดว่ามีอะไรทับ ล้น หรือเล็กเกินไป

export type Size = { name: string; w: number; h: number };
export const SIZES: Size[] = [
  { name: "จอใหญ่ 2560×1249", w: 2560, h: 1249 },
  { name: "คอม 1366×577", w: 1366, h: 577 },
  { name: "แท็บเล็ต 820×1100", w: 820, h: 1100 },
  { name: "มือถือ 390×844", w: 390, h: 844 },
  { name: "มือถือเล็ก 375×553", w: 375, h: 553 },
  { name: "มือถือนอน 844×390", w: 844, h: 390 },
];
/** แมพที่รู้เฉลย ขวา ขึ้น ซ้าย ขึ้น ขวา · ขึ้นทันทีตกหลุม · ขวา ขึ้น ขวา โดนหนาม */
export const MAP = "01TP-2R0C";

export const sleep = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
type Box = { left: number; top: number; right: number; bottom: number };

/** ของที่ตาเห็นเป็นชิ้น ๆ ชิ้นที่ไม่ได้อยู่ข้างในกันต้องไม่ทับกัน */
const PIECES =
  "button, input, output, h1, h2, h3, p, label, legend, figcaption, canvas[role=img], .bench-board, .bars li > *, .compare th, .compare td, .count, .hearts, .cubes, .digits, .logo";
const WORDS = new Set(["OUTPUT", "H2", "H3", "P", "LABEL", "LEGEND", "FIGCAPTION"]);

/** โครมบล็อกการวาดสามมิติชั่วคราวหลังการ์ดจอสะดุด รอจนกลับมา จะได้ไม่โทษเกมผิด */
async function gpuIsBack() {
  for (let i = 0; i < 150; i++) {
    const gl = document.createElement("canvas").getContext("webgl2");
    if (gl) return gl.getExtension("WEBGL_lose_context")?.loseContext();
    await sleep(1000);
  }
  throw new Error("โครมไม่ยอมให้วาดสามมิติ ปิดเปิดโครมแล้วลองใหม่");
}

export class Game {
  readonly errors: string[] = [];
  private constructor(
    readonly frame: HTMLIFrameElement,
    readonly size: Size,
  ) {}

  static async open(size: Size, hash: string): Promise<Game> {
    const stand = document.querySelector("#stand") as HTMLElement;
    for (const old of stand.querySelectorAll("iframe")) {
      // คืนการ์ดจอก่อนทิ้งกรอบ ไม่งั้นโครมนับว่าเว็บนี้ทำการ์ดจอล้มแล้วบล็อก
      for (const c of old.contentDocument?.querySelectorAll("canvas") ?? [])
        if (c.dataset.engine) c.getContext("webgl2")?.getExtension("WEBGL_lose_context")?.loseContext();
      old.remove();
    }
    await gpuIsBack();
    const frame = document.createElement("iframe");
    frame.width = String(size.w);
    frame.height = String(size.h);
    const fit = Math.min(1, (stand.clientWidth - 32) / size.w, (stand.clientHeight - 32) / size.h);
    frame.style.transform = `scale(${fit})`;
    // ที่อยู่ต้องไม่ซ้ำเดิม ไม่งั้นเปลี่ยนแค่หลัง # แล้วหน้าไม่โหลดใหม่
    frame.src = `/index.html?t=${performance.now()}${hash}`;
    const game = new Game(frame, size);
    stand.append(frame);
    await new Promise((r) => frame.addEventListener("load", r, { once: true }));
    const { win } = game;
    win.addEventListener("error", (e) => game.errors.push(e.message));
    win.addEventListener("unhandledrejection", (e) => game.errors.push(String(e.reason)));
    const say = win.console.error;
    win.console.error = (...a: unknown[]) => {
      game.errors.push(a.map(String).join(" ").slice(0, 160));
      say(...a);
    };
    return game;
  }

  get win() {
    return this.frame.contentWindow as Window & typeof globalThis;
  }
  get doc() {
    return this.frame.contentDocument as Document;
  }
  all(css: string) {
    return [...this.doc.querySelectorAll<HTMLElement>(css)];
  }
  one(css: string): HTMLElement {
    const el = this.doc.querySelector<HTMLElement>(css);
    if (!el) throw new Error(`ไม่พบ ${css}`);
    return el;
  }
  has(css: string) {
    return !!this.doc.querySelector(css);
  }

  /** รอจนเป็นจริง ไม่ใช่รอเวลาตายตัว */
  async until(what: string, test: () => unknown, ms = 10_000) {
    for (const end = performance.now() + ms; performance.now() < end; await sleep(40)) if (test()) return;
    throw new Error(`รอแล้วไม่เกิด ${what}`);
  }
  /** รอแอนิเมชันที่มีวันจบให้จบ */
  async still() {
    await sleep(60);
    const finite = this.doc.getAnimations().filter((a) => a.effect?.getComputedTiming().endTime !== Infinity);
    await Promise.race([Promise.allSettled(finite.map((a) => a.finished)), sleep(3000)]);
  }
  ready() {
    return this.until("กระดานสามมิติ", () => this.has("canvas[data-engine]") && !this.has(".mold"), 30_000);
  }
  async go(hash: string) {
    this.win.location.hash = hash;
    await sleep(80);
    await this.still();
  }

  key(code: string, more: KeyboardEventInit = {}) {
    const opts = { code, key: code === "Escape" ? "Escape" : code, bubbles: true, cancelable: true, ...more };
    (this.doc.activeElement ?? this.doc.body).dispatchEvent(new this.win.KeyboardEvent("keydown", opts));
  }
  private point(type: string, at: Element, x: number, y: number) {
    const Kind = type.startsWith("pointer") ? this.win.PointerEvent : this.win.MouseEvent;
    at.dispatchEvent(
      new Kind(type, { bubbles: true, cancelable: true, clientX: x, clientY: y, detail: 1, view: this.win }),
    );
  }
  /** กดกลางปุ่มเหมือนนิ้วจริง ปุ่มโดนบังหรืออยู่นอกจอคือกดไม่ได้ */
  async tap(target: string | HTMLElement) {
    const el = typeof target === "string" ? this.one(target) : target;
    el.scrollIntoView({ block: "nearest" });
    const r = el.getBoundingClientRect();
    const [x, y] = [(r.left + r.right) / 2, (r.top + r.bottom) / 2];
    const hit = this.doc.elementFromPoint(x, y);
    if (!hit || !el.contains(hit)) throw new Error(`กด ${nameOf(el)} ไม่ได้ ตรงนั้นคือ ${nameOf(hit)}`);
    for (const t of ["pointerdown", "mousedown", "pointerup", "mouseup", "click"]) this.point(t, hit, x, y);
    await sleep(60);
  }
  /** กดที่ว่างนอกกล่อง ไม่โดนปุ่มไหน */
  async tapOutside(css: string) {
    const box = this.one(css).getBoundingClientRect();
    for (let y = this.size.h - 6; y > 0; y -= 12)
      for (let x = 6; x < this.size.w; x += 12) {
        const hit = this.doc.elementFromPoint(x, y);
        const inside = x > box.left && x < box.right && y > box.top && y < box.bottom;
        if (!hit || inside || hit.closest("button, input")) continue;
        this.point("pointerdown", hit, x, y);
        this.point("pointerup", hit, x, y);
        return sleep(60);
      }
    throw new Error("ไม่มีที่ว่างให้กดนอกกล่อง");
  }
  /** ลากนิ้วบนกระดาน */
  async swipe(dx: number, dy: number) {
    const r = this.one(".hole").getBoundingClientRect();
    const [x, y] = [(r.left + r.right) / 2, (r.top + r.bottom) / 2];
    const at = this.doc.elementFromPoint(x, y) ?? this.doc.body;
    this.point("pointerdown", at, x, y);
    for (let i = 1; i <= 6; i++) this.point("pointermove", at, x + (dx * i) / 6, y + (dy * i) / 6);
    this.point("pointerup", at, x + dx, y + dy);
    await sleep(60);
  }
  fill(css: string, value: string) {
    const el = this.one(css) as HTMLInputElement;
    Object.getOwnPropertyDescriptor(this.win.HTMLInputElement.prototype, "value")?.set?.call(el, value);
    el.dispatchEvent(new this.win.Event("input", { bubbles: true }));
    return sleep(60);
  }

  /** ชิ้นที่เห็นอยู่ตอนนี้ พร้อมกรอบที่ตาเห็น */
  private pieces(root: ParentNode): { el: HTMLElement; boxes: Box[] }[] {
    const { w, h } = this.size;
    return [...root.querySelectorAll<HTMLElement>(PIECES)].flatMap((el) => {
      if (!el.checkVisibility({ opacityProperty: true, visibilityProperty: true })) return [];
      let raw: DOMRect[] = [el.getBoundingClientRect()];
      if (WORDS.has(el.tagName)) {
        const range = this.doc.createRange();
        range.selectNodeContents(el);
        raw = [...range.getClientRects()];
      }
      const boxes = raw
        .map((r) => ({
          left: Math.max(0, r.left),
          top: Math.max(0, r.top),
          right: Math.min(w, r.right),
          bottom: Math.min(h, r.bottom),
        }))
        .filter((b) => b.right - b.left > 1 && b.bottom - b.top > 1);
      return boxes.length ? [{ el, boxes }] : [];
    });
  }
  private get page(): ParentNode {
    return this.doc.querySelector(".settings") ?? this.doc.querySelector(".sheet") ?? this.one(".play");
  }

  /** คู่ที่ทับกันตอนนี้ */
  overlaps(): string[] {
    const list = this.pieces(this.page);
    const out: string[] = [];
    list.forEach((a, i) => {
      for (const b of list.slice(i + 1)) {
        if (a.el.contains(b.el) || b.el.contains(a.el)) continue;
        const deep = a.boxes.some((p) =>
          b.boxes.some(
            (q) =>
              Math.min(p.right, q.right) - Math.max(p.left, q.left) > 3 &&
              Math.min(p.bottom, q.bottom) - Math.max(p.top, q.top) > 6,
          ),
        );
        if (deep) out.push(`${nameOf(a.el)} ทับ ${nameOf(b.el)}`);
      }
    });
    return out;
  }
  /** ของที่ล้นซ้ายขวา ปุ่มที่เล็กกว่านิ้ว ข้อความที่โดนตัด */
  misfits(): string[] {
    const out: string[] = [];
    const { w } = this.size;
    for (const el of (this.page as HTMLElement).querySelectorAll<HTMLElement>(PIECES)) {
      const r = el.getBoundingClientRect();
      if (!r.width || !el.checkVisibility()) continue;
      if (r.left < -1 || r.right > w + 1)
        out.push(`${nameOf(el)} ล้นจอ ${Math.round(r.left)} ถึง ${Math.round(r.right)} จาก ${w}`);
      if (el.tagName === "H1") {
        const lines = this.doc.createRange();
        lines.selectNodeContents(el);
        const tops = [...lines.getClientRects()].map((b) => b.top);
        if (!el.matches(".logo") && Math.max(...tops) - Math.min(...tops) > 8) out.push(`${nameOf(el)} หัวข้อตกบรรทัด`);
      }
      if (el.tagName !== "BUTTON" && el.tagName !== "INPUT") continue;
      if (r.height < 43.5 || r.width < 43.5)
        out.push(`${nameOf(el)} เล็กไป ${Math.round(r.width)}×${Math.round(r.height)}`);
      if (el.scrollWidth > el.clientWidth + 1) out.push(`${nameOf(el)} ข้อความล้นปุ่ม`);
    }
    return out;
  }
  /** เลื่อนตั้งแต่บนสุดถึงล่างสุด ดูทุกช่วงว่ามีอะไรทับกันไหม */
  async sweep(): Promise<string[]> {
    const found = new Set<string>(this.misfits());
    const scroll = this.doc.querySelector<HTMLElement>(".sheet-scroll");
    const end = scroll ? scroll.scrollHeight - scroll.clientHeight : 0;
    const stride = Math.max(60, this.size.h * 0.22);
    for (let y = 0; ; y += stride) {
      if (scroll) {
        scroll.scrollTop = Math.min(y, end);
        await sleep(30);
      }
      for (const o of this.overlaps()) found.add(`${o}${scroll ? ` ตอนเลื่อน ${Math.round(Math.min(y, end))}` : ""}`);
      if (y >= end) break;
    }
    if (scroll) scroll.scrollTop = 0;
    return [...found];
  }
}

export function nameOf(el: Element | null): string {
  if (!el) return "นอกจอ";
  const text = (el.getAttribute("aria-label") ?? el.textContent ?? "").trim().slice(0, 24);
  const kind = el.getAttribute("class")?.trim().split(/\s+/)[0];
  return `${el.tagName.toLowerCase()}${kind ? `.${kind}` : ""}${text ? ` "${text}"` : ""}`;
}
