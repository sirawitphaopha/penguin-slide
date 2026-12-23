// หัวใจกับแถวก้อนน้ำแข็ง ก้อนละหนึ่งครั้งที่กด จำนวนช่องเท่าเฉลย เกินแล้วเป็นก้อนแดง
import { Heart } from "lucide-react";
import { useWords } from "../lib/lang";
import type { View } from "../lib/useGame";
import type { Words } from "../text/th";

const HEARTS = 3;
const MOST_EXTRA = 5;

function message(view: View, t: Words["play"]): string {
  if (view.tip) return t.tip(t.slide[view.tip.dir] ?? "", view.tip.left);
  if (view.presses === 0) return t.start;
  if (view.presses > view.best && !view.ending) return t.over;
  return "";
}

export function Dock({ view }: { view: View }) {
  const t = useWords().play;
  const extra = Math.max(0, view.presses - view.best);
  const cubes = view.best + Math.min(extra, MOST_EXTRA);
  const style = (i: number) => ({ "--i": i }) as React.CSSProperties;
  return (
    <div className="dock">
      <div className="hearts" role="img" aria-label={t.hearts(view.hearts, HEARTS)}>
        {Array.from({ length: HEARTS }, (_, i) => (
          <Heart key={`${i}-${i < view.hearts}`} data-gone={i >= view.hearts} style={style(i)} />
        ))}
      </div>
      <div className="cubes" role="img" aria-label={t.presses(view.presses, view.best)}>
        {Array.from({ length: cubes }, (_, i) => (
          <i key={i} className="cube" data-on={i < view.presses} data-over={i >= view.best} style={style(i)} />
        ))}
      </div>
      <span className="count">
        {view.presses} / {view.best}
      </span>
      <p className="say" role="status" aria-live="polite">
        {message(view, t)}
      </p>
    </div>
  );
}
