// หัวใจกับแถวก้อนน้ำแข็ง ก้อนละหนึ่งครั้งที่กด จำนวนช่องเท่าเฉลย เกินแล้วเป็นก้อนแดง
import { Heart } from "lucide-react";
import type { View } from "../lib/useGame";

const HEARTS = 3;
const MOST_EXTRA = 5;
const WAY = ["ขึ้น", "ไปทางขวา", "ลง", "ไปทางซ้าย"];

function message(view: View): string {
  if (view.tip) return `ไถล${WAY[view.tip.dir]} เหลืออีก ${view.tip.left} ครั้งถึงปลา`;
  if (view.presses === 0) return "พาเพนกวินไปหาปลา ระวังหนามกับหลุม";
  if (view.presses > view.best && !view.ending) return "กดเกินทางสั้นที่สุดแล้ว ยังไปต่อได้";
  return "";
}

export function Dock({ view }: { view: View }) {
  const extra = Math.max(0, view.presses - view.best);
  const cubes = view.best + Math.min(extra, MOST_EXTRA);
  const style = (i: number) => ({ "--i": i }) as React.CSSProperties;
  return (
    <div className="dock">
      <div className="hearts" role="img" aria-label={`หัวใจเหลือ ${view.hearts} จาก ${HEARTS}`}>
        {Array.from({ length: HEARTS }, (_, i) => (
          <Heart key={`${i}-${i < view.hearts}`} data-gone={i >= view.hearts} style={style(i)} />
        ))}
      </div>
      <div className="cubes" role="img" aria-label={`กดไป ${view.presses} ครั้ง ทางสั้นที่สุด ${view.best} ครั้ง`}>
        {Array.from({ length: cubes }, (_, i) => (
          <i key={i} className="cube" data-on={i < view.presses} data-over={i >= view.best} style={style(i)} />
        ))}
      </div>
      <span className="count">
        {view.presses} / {view.best}
      </span>
      <p className="say" role="status" aria-live="polite">
        {message(view)}
      </p>
    </div>
  );
}
