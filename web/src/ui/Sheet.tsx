// แผ่นหน้าที่ไถลเข้ามาทับฉาก ขอบเป็นน้ำแข็งแตก
import { useEffect, useLayoutEffect, useRef } from "react";
import { play } from "../lib/sound";

type Props = { title: string; leaving: boolean; back: React.ReactNode; from: string; children: React.ReactNode };

export function Sheet({ title, leaving, back, from, children }: Props) {
  const box = useRef<HTMLDivElement>(null);
  // เปิดหน้าใหม่ต้องเริ่มที่บนสุดเสมอ
  useLayoutEffect(() => {
    if (box.current) box.current.scrollTop = 0;
  }, []);
  // เสียงแผ่นไถลเข้ามาชนขอบ และไถลออก
  useEffect(() => play("sheet", { gain: leaving ? 0.45 : 1 }), [leaving]);
  return (
    <main className="sheet" data-leaving={leaving} style={{ "--from": from } as React.CSSProperties}>
      <div className="sheet-scroll" ref={box}>
        <header className="sheet-head">
          <h1>{title}</h1>
          {back}
        </header>
        {children}
      </div>
    </main>
  );
}
