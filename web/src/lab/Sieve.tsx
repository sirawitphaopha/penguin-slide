// ตะแกรงคัดแมพ สุ่มกี่แผ่น ทิ้งเพราะอะไร เหลือกี่แผ่น แผ่นไหนชนะ
import type { BoardFacts, TraceFacts } from "../lib/brain";
import { useWords } from "../lib/lang";
import { MiniMap } from "../ui/MiniMap";

const planOf = (b: BoardFacts) => ({
  side: Math.round(Math.sqrt(b.tiles.length)),
  tiles: b.tiles,
  start: b.start,
  goal: b.goal,
});

export function Sieve({ trace }: { trace: TraceFacts }) {
  const words = useWords();
  const t = words.sieve;
  const finals = [trace.chosen, ...trace.runnersUp].sort((a, b) => b.charm - a.charm);
  const most = Math.max(1, ...trace.rejected);
  const thrown = trace.tried - finals.length;
  return (
    <section className="panel">
      <h2>{t.title}</h2>
      <p>
        {t
          .story(trace.tried.toLocaleString("en-US"), thrown.toLocaleString("en-US"), String(finals.length))
          .map((part, i) => (i % 2 ? <b key={i}>{part}</b> : part))}
      </p>
      <ul className="bars">
        {words.rejects.map((r, i) => {
          const n = trace.rejected[i] ?? 0;
          return (
            <li key={r.name} title={r.about}>
              <span>{r.name}</span>
              <i>
                <em style={{ width: `${(n / most) * 100}%` }} />
              </i>
              <b>{n.toLocaleString("en-US")}</b>
              <small>{r.about}</small>
            </li>
          );
        })}
      </ul>
      {trace.thrown.length > 0 && (
        <>
          <h3>{t.thrown}</h3>
          <div className="thumbs">
            {trace.thrown.slice(0, 6).map((b, i) => (
              <figure key={i} data-bad>
                <MiniMap plan={planOf(b)} label={t.thrownFor(words.rejects[b.reject]?.name ?? "")} size={220} />
                <figcaption>{words.rejects[b.reject]?.name}</figcaption>
              </figure>
            ))}
          </div>
        </>
      )}
      <h3>{t.finals}</h3>
      <p>{t.charm}</p>
      <div className="thumbs">
        {finals.map((b, i) => (
          <figure key={i} data-win={b === trace.chosen}>
            <MiniMap plan={planOf(b)} label={t.finalist(b.charm)} size={220} />
            <figcaption>
              <b>{b.charm}</b> {t.points}
              <br />
              {t.decoys(b.decoys)}
              <br />
              {t.best(b.best)}
            </figcaption>
          </figure>
        ))}
      </div>
    </section>
  );
}
