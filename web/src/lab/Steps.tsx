// คำอธิบายสี่ขั้น กดที่ขั้นไหน เส้นเวลากระโดดไปขั้นนั้น
import type { TraceFacts } from "../lib/brain";
import { useWords } from "../lib/lang";
import type { Phase, Timeline } from "./useTimeline";

export function Steps({ trace, time }: { trace: TraceFacts; time: Timeline }) {
  const words = useWords();
  const t = words.steps;
  const method = words.methods[trace.method];
  const stops = trace.stops.length / 4;
  const spikes = trace.dangers.filter((c) => trace.chosen.tiles[c] === 2).length;
  const hurt = 3 - (trace.path.at(-1) ?? 3);
  const steps: { phase: Phase; name: string; text: string }[] = [
    { phase: "rocks", name: t.rocks, text: t.rocksText(method?.name ?? "", method?.about ?? "", trace.order.length) },
    { phase: "dangers", name: t.dangers, text: t.dangersText(spikes, trace.dangers.length - spikes) },
    { phase: "search", name: t.search, text: t.searchText(stops) },
    { phase: "answer", name: t.answer, text: t.answerText(trace.chosen.best, hurt) },
  ];
  return (
    <ol className="steps">
      {steps.map((s, i) => (
        <li key={s.phase} data-on={time.moment?.phase === s.phase}>
          <button type="button" onClick={() => time.jump(s.phase)}>
            <b>{i + 1}</b>
            <strong>{s.name}</strong>
          </button>
          <p>{s.text}</p>
        </li>
      ))}
    </ol>
  );
}
