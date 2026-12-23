// แผ่นสรุปตอนถึงปลา ตกน้ำ หรือหัวใจหมด
import { ArrowRight, RotateCcw, Undo2 } from "lucide-react";
import { useEffect, useRef } from "react";
import { play } from "../lib/sound";
import type { View } from "../lib/useGame";
import { Ice } from "../ui/Ice";

type Props = { view: View; onNext: () => void; onAgain: () => void; onUndo: () => void };

export function Result({ view, onNext, onAgain, onUndo }: Props) {
  const box = useRef<HTMLDivElement>(null);
  const won = view.ending === "win";
  useEffect(() => {
    box.current?.querySelector("button")?.focus({ preventScroll: true });
    // ก้อนคะแนนไถลมาชนที่ 58% ของแอนิเมชัน 0.7 วินาที เสียงต้องตรงตอนชน
    if (won)
      [...String(view.score)].forEach((_, i) =>
        play("clack", { after: 0.25 + i * 0.13 + 0.41, pan: i * 0.4 - 0.4, gain: 0.6 }),
      );
    // แผ่นนี้ถูกสร้างใหม่ทุกครั้งที่จบ จึงฟังแค่ครั้งแรก
    // oxlint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const title = won
    ? view.score === 100
      ? "ทางสั้นที่สุดพอดี"
      : "ได้ปลาแล้ว"
    : view.ending === "sunk"
      ? "ตกหลุมน้ำแข็ง"
      : "หัวใจหมดแล้ว";
  return (
    <div className="result" ref={box} role="dialog" aria-label={title}>
      <h2>{title}</h2>
      {won ? (
        <>
          <div className="digits" role="img" aria-label={`คะแนน ${view.score}`}>
            {[...String(view.score)].map((d, i) => (
              <b key={i} style={{ "--i": i } as React.CSSProperties}>
                {d}
              </b>
            ))}
          </div>
          <p>
            กด {view.presses} ครั้ง ทางสั้นที่สุด {view.best} ครั้ง
            <br />
            เหลือหัวใจ {view.hearts} ดวง{view.hints > 0 && ` ใช้ใบ้ ${view.hints} ครั้ง`}
          </p>
        </>
      ) : (
        <p>{view.ending === "sunk" ? "ผ่านหลุมเมื่อไหร่ตกน้ำทันที" : "ผ่านหนามหนึ่งครั้งเสียหัวใจหนึ่งดวง"}</p>
      )}
      <div className="row">
        {won ? (
          <Ice tone="fish" cap data-cue="none" icon={ArrowRight} onClick={onNext}>
            แมพต่อไป
          </Ice>
        ) : (
          <Ice tone="fish" cap data-cue="none" icon={Undo2} onClick={onUndo}>
            ย้อนกลับไปก่อนหน้า
          </Ice>
        )}
        <Ice data-cue="none" icon={RotateCcw} onClick={onAgain}>
          เริ่มใหม่
        </Ice>
        {!won && (
          <Ice tone="snow" data-cue="none" icon={ArrowRight} onClick={onNext}>
            ข้ามแมพนี้
          </Ice>
        )}
      </div>
    </div>
  );
}
