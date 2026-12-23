// แผ่นสรุปตอนถึงปลา ตกน้ำ หรือหัวใจหมด
import { ArrowRight, RotateCcw, Undo2 } from "lucide-react";
import { useEffect, useRef } from "react";
import { useWords } from "../lib/lang";
import { play } from "../lib/sound";
import type { View } from "../lib/useGame";
import { Ice } from "../ui/Ice";

type Props = { view: View; onNext: () => void; onAgain: () => void; onUndo: () => void };

export function Result({ view, onNext, onAgain, onUndo }: Props) {
  const t = useWords().result;
  const again = useWords().play.restart;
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
  const title = won ? (view.score === 100 ? t.perfect : t.won) : view.ending === "sunk" ? t.sunk : t.hurt;
  return (
    <div className="result" ref={box} role="dialog" aria-label={title}>
      <h2>{title}</h2>
      {won ? (
        <>
          <div className="digits" role="img" aria-label={t.score(view.score)}>
            {[...String(view.score)].map((d, i) => (
              <b key={i} style={{ "--i": i } as React.CSSProperties}>
                {d}
              </b>
            ))}
          </div>
          <p>
            {t.presses(view.presses, view.best)}
            <br />
            {t.left(view.hearts, view.hints)}
          </p>
        </>
      ) : (
        <p>{view.ending === "sunk" ? t.whySunk : t.whyHurt}</p>
      )}
      <div className="row">
        {won ? (
          <Ice tone="fish" cap data-cue="none" icon={ArrowRight} onClick={onNext}>
            {t.next}
          </Ice>
        ) : (
          <Ice tone="fish" cap data-cue="none" icon={Undo2} onClick={onUndo}>
            {t.undo}
          </Ice>
        )}
        <Ice data-cue="none" icon={RotateCcw} onClick={onAgain}>
          {again}
        </Ice>
        {!won && (
          <Ice tone="snow" data-cue="none" icon={ArrowRight} onClick={onNext}>
            {t.skip}
          </Ice>
        )}
      </div>
    </div>
  );
}
