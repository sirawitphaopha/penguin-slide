// คำอธิบายสี่ขั้น กดที่ขั้นไหน เส้นเวลากระโดดไปขั้นนั้น
import type { TraceFacts } from "../lib/brain";
import { METHODS } from "../lib/words";
import type { Phase, Timeline } from "./useTimeline";

export function Steps({ trace, time }: { trace: TraceFacts; time: Timeline }) {
  const method = METHODS[trace.method];
  const stops = trace.stops.length / 4;
  const spikes = trace.dangers.filter((c) => trace.chosen.tiles[c] === 2).length;
  const hurt = 3 - (trace.path.at(-1) ?? 3);
  const steps: { phase: Phase; name: string; text: string }[] = [
    {
      phase: "rocks",
      name: "วางหิน",
      text: `แมพนี้ใช้วิธี${method?.name} ${method?.about} วางไป ${trace.order.length} ก้อน แล้วเลือกจุดเริ่มกับที่อยู่ของปลา`,
    },
    {
      phase: "dangers",
      name: "วางหนามกับหลุม",
      text: `วางเฉพาะช่องที่เพนกวินไถลผ่านจริง วางที่อื่นไม่มีใครเจอ แมพนี้มีหนาม ${spikes} จุด หลุม ${trace.dangers.length - spikes} จุด`,
    },
    {
      phase: "search",
      name: "ไล่ทุกทาง",
      text: `จากจุดเริ่มลองกดครบสี่ทิศ จุดที่หยุดได้ลองกดต่ออีกสี่ทิศ ไล่ไปจนไม่มีจุดใหม่ ตัวเลขคือกดกี่ครั้งถึง แมพนี้เจอ ${stops} สภาพ นับช่องเดียวกันที่หัวใจไม่เท่ากันแยกกัน`,
    },
    {
      phase: "answer",
      name: "เดินย้อนหาเฉลย",
      text: `เริ่มจากปลาเดินย้อนกลับมา ได้ทางที่สั้นที่สุด ${trace.chosen.best} ครั้ง ${hurt ? `ทางนี้ต้องยอมเสียหัวใจ ${hurt} ดวง` : "ไม่เสียหัวใจเลย"}`,
    },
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
