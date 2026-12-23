// ตะแกรงคัดแมพ สุ่มกี่แผ่น ทิ้งเพราะอะไร เหลือกี่แผ่น แผ่นไหนชนะ
import type { BoardFacts, TraceFacts } from "../lib/brain";
import { REJECTS } from "../lib/words";
import { MiniMap } from "../ui/MiniMap";

const planOf = (b: BoardFacts) => ({
  side: Math.round(Math.sqrt(b.tiles.length)),
  tiles: b.tiles,
  start: b.start,
  goal: b.goal,
});

export function Sieve({ trace }: { trace: TraceFacts }) {
  const finals = [trace.chosen, ...trace.runnersUp].sort((a, b) => b.charm - a.charm);
  const most = Math.max(1, ...trace.rejected);
  const thrown = trace.tried - finals.length;
  return (
    <section className="panel">
      <h2>กว่าจะได้แมพนี้</h2>
      <p>
        รหัสเดียวกันสุ่มได้ลำดับเดิมเสมอ รหัสนี้ลองไป <b>{trace.tried.toLocaleString("th-TH")}</b> แผ่น ทิ้ง{" "}
        <b>{thrown.toLocaleString("th-TH")}</b> แผ่น เหลือ <b>{finals.length}</b> แผ่นที่ผ่านทุกข้อ แล้วเลือกแผ่นที่ลวงที่สุด
      </p>
      <ul className="bars">
        {REJECTS.map((r, i) => {
          const n = trace.rejected[i] ?? 0;
          return (
            <li key={r.name} title={r.about}>
              <span>{r.name}</span>
              <i>
                <em style={{ width: `${(n / most) * 100}%` }} />
              </i>
              <b>{n.toLocaleString("th-TH")}</b>
              <small>{r.about}</small>
            </li>
          );
        })}
      </ul>
      {trace.thrown.length > 0 && (
        <>
          <h3>ตัวอย่างแผ่นที่ทิ้ง</h3>
          <div className="thumbs">
            {trace.thrown.slice(0, 6).map((b, i) => (
              <figure key={i} data-bad>
                <MiniMap plan={planOf(b)} label={`แมพที่ถูกทิ้งเพราะ${REJECTS[b.reject]?.name}`} size={220} />
                <figcaption>{REJECTS[b.reject]?.name}</figcaption>
              </figure>
            ))}
          </div>
        </>
      )}
      <h3>รอบสุดท้าย</h3>
      <p>คะแนนมาจากจำนวนทางลวงคูณสิบ บวกจำนวนจุดหยุด ทางที่กดแล้วตายนับเป็นสองทางลวง</p>
      <div className="thumbs">
        {finals.map((b, i) => (
          <figure key={i} data-win={b === trace.chosen}>
            <MiniMap plan={planOf(b)} label={`แมพที่เข้ารอบ คะแนน ${b.charm}`} size={220} />
            <figcaption>
              <b>{b.charm}</b> คะแนน
              <br />
              {b.decoys} ทางลวง
              <br />
              เฉลย {b.best} ครั้ง
            </figcaption>
          </figure>
        ))}
      </div>
    </section>
  );
}
