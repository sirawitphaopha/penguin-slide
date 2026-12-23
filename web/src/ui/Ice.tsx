// ปุ่มก้อนน้ำแข็ง กดแล้วมีเศษกระเด็น
import type { LucideIcon } from "lucide-react";
import type { ButtonHTMLAttributes, MouseEvent } from "react";

const calm = matchMedia("(prefers-reduced-motion: reduce)");

/** เศษน้ำแข็งกระเด็นออกจากจุดหนึ่งบนจอ */
export function chips(x: number, y: number, count = 9) {
  if (calm.matches) return;
  for (let i = 0; i < count; i++) {
    const el = document.createElement("i");
    el.className = "chip";
    el.style.left = `${x}px`;
    el.style.top = `${y}px`;
    document.body.append(el);
    const a = (i / count) * Math.PI * 2 + Math.random();
    const far = 34 + Math.random() * 44;
    const [dx, dy] = [Math.cos(a) * far, Math.sin(a) * far];
    el.animate(
      [
        { transform: "translate(0,0) rotate(0) scale(1.3)" },
        { transform: `translate(${dx}px,${dy - 16}px) rotate(180deg) scale(1)`, offset: 0.55 },
        { transform: `translate(${dx * 1.15}px,${dy + 34}px) rotate(320deg) scale(0)` },
      ],
      { duration: 480 + Math.random() * 180, easing: "cubic-bezier(.2,.7,.5,1)" },
    ).onfinish = () => el.remove();
  }
}

type Props = Omit<ButtonHTMLAttributes<HTMLButtonElement>, "disabled"> & {
  icon?: LucideIcon;
  tone?: "ice" | "fish" | "buoy" | "snow";
  /** มีหิมะเกาะขอบบน */
  cap?: boolean;
  keycap?: string;
  off?: boolean;
};

export function Ice({ icon: Icon, tone = "ice", cap, keycap, off, onClick, children, ...rest }: Props) {
  const press = (e: MouseEvent<HTMLButtonElement>) => {
    if (off) return;
    const r = e.currentTarget.getBoundingClientRect();
    // กดด้วยแป้นพิมพ์ไม่มีตำแหน่งเมาส์ ใช้กลางปุ่มแทน
    chips(e.detail ? e.clientX : r.x + r.width / 2, e.detail ? e.clientY : r.y + r.height / 2);
    onClick?.(e);
  };
  return (
    <button
      type="button"
      {...rest}
      className={`ice ${rest.className ?? ""}`}
      data-tone={tone}
      data-cap={cap || undefined}
      aria-disabled={off || undefined}
      onClick={press}
    >
      <span className="ice-shine" />
      {Icon && <Icon aria-hidden />}
      {children}
      {keycap && <kbd className="keycap">{keycap}</kbd>}
    </button>
  );
}
