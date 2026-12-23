// ชื่อเกม ตัวอักษรหล่นลงมาทีละตัว มีดาววิบวับรอบ ๆ
import { useLang, useWords } from "../lib/lang";

// ตัดตามตัวที่ตาเห็น สระกับวรรณยุกต์ต้องติดอยู่กับพยัญชนะ
const cutter = new Intl.Segmenter("th", { granularity: "grapheme" });
const cut = (text: string) => [...cutter.segment(text)].map((s) => (s.segment === " " ? "\u00a0" : s.segment));
const stars = [
  { left: "-6px", top: "2px", s: 22, d: 0 },
  { left: "31%", top: "-7px", s: 14, d: 0.9 },
  { left: "63%", top: "78%", s: 18, d: 1.5 },
  { left: "97%", top: "8px", s: 24, d: 0.5 },
];

export function Logo() {
  const lang = useLang();
  const [front, back] = useWords().name;
  const letters = [...cut(front).map((ch) => ({ ch, sun: false })), ...cut(back).map((ch) => ({ ch, sun: true }))];
  return (
    <h1 className="logo" aria-label={front + back}>
      {letters.map(({ ch, sun }, i) => (
        <span key={`${lang}${i}`} data-sun={sun} aria-hidden style={{ "--i": i } as React.CSSProperties}>
          {ch}
        </span>
      ))}
      {stars.map((s) => (
        <i
          key={s.left}
          className="twinkle"
          style={{ left: s.left, top: s.top, "--s": `${s.s}px`, "--d": `${s.d}s` } as React.CSSProperties}
        />
      ))}
    </h1>
  );
}
