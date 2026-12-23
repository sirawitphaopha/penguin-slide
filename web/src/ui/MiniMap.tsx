// ภาพย่อของแมพ วาดครั้งเดียว ยืดตามกล่อง
import { useEffect, useRef } from "react";
import type { Plan } from "../lib/board";
import { drawPlan } from "../lib/flat";

export function MiniMap({ plan, label, size = 300 }: { plan: Plan; label: string; size?: number }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = ref.current?.getContext("2d");
    if (c) drawPlan(c, plan, size);
  }, [plan, size]);
  return (
    <canvas
      ref={ref}
      width={size}
      height={size}
      role="img"
      aria-label={label}
      className="block h-auto w-full rounded-md"
    />
  );
}
