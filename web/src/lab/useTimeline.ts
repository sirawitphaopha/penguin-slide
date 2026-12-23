// เส้นเวลาของการสร้างแมพหนึ่งแผ่น เดินทีละขั้น เล่น หยุด ลาก
import { useCallback, useEffect, useMemo, useState } from "react";
import type { TraceFacts } from "../lib/brain";

export type Phase = "rocks" | "dangers" | "search" | "answer";
export type Moment = { phase: Phase; /** ทำไปแล้วกี่อย่างในช่วงนี้ */ done: number; of: number };
const PACE: Record<Phase, number> = { rocks: 130, dangers: 420, search: 620, answer: 380 };

export function useTimeline(trace: TraceFacts | null) {
  const moments = useMemo<Moment[]>(() => {
    if (!trace) return [];
    const waves = Math.max(0, ...trace.stops.filter((_, i) => i % 4 === 2));
    const run = (phase: Phase, of: number, first = 1): Moment[] =>
      Array.from({ length: of - first + 1 }, (_, i) => ({ phase, done: i + first, of }));
    return [
      ...run("rocks", trace.order.length, 0),
      ...run("dangers", trace.dangers.length),
      ...run("search", waves, 0),
      ...run("answer", trace.path.length / 2 - 1),
    ];
  }, [trace]);
  const [at, setAt] = useState(0);
  const [playing, setPlaying] = useState(true);
  const [speed, setSpeed] = useState(1);
  const last = moments.length - 1;

  useEffect(() => {
    setAt(0);
    setPlaying(true);
  }, [trace]);
  const phase = moments[at]?.phase;
  useEffect(() => {
    if (!playing || !phase) return;
    if (at >= last) return setPlaying(false);
    const t = setTimeout(() => setAt((a) => Math.min(last, a + 1)), PACE[phase] / speed);
    return () => clearTimeout(t);
  }, [playing, at, last, phase, speed]);

  const seek = useCallback(
    (to: number) => {
      setPlaying(false);
      setAt(Math.max(0, Math.min(last, to)));
    },
    [last],
  );
  const toggle = useCallback(() => {
    if (at >= last) setAt(0);
    setPlaying((p) => (at >= last ? true : !p));
  }, [at, last]);
  const jump = useCallback(
    (to: Phase) => {
      setAt(
        Math.max(
          0,
          moments.findIndex((m) => m.phase === to),
        ),
      );
      setPlaying(true);
    },
    [moments],
  );
  return { moments, at, last, moment: moments[at], playing, speed, setSpeed, seek, toggle, jump };
}
export type Timeline = ReturnType<typeof useTimeline>;
