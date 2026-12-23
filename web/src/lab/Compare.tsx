// เทียบวิธีวางหินห้าแบบ สุ่มเท่ากันแล้วนับ กดแถวเพื่อสร้างแมพด้วยวิธีนั้น
import { useEffect, useState } from "react";
import { ask } from "../lib/brain";
import { useWords } from "../lib/lang";

const RUNS = 400;
type Row = { pass: number; stops: number; decoys: number };
const MEASURES = [
  { key: "pass", unit: "%", digits: 1 },
  { key: "stops", unit: "", digits: 0 },
  { key: "decoys", unit: "", digits: 1 },
] as const;

export function Compare({
  level,
  method,
  onPick,
}: {
  level: number;
  method: number;
  onPick: (method: number) => void;
}) {
  const words = useWords();
  const t = words.compare;
  const [rows, setRows] = useState<(Row | null)[]>([]);
  useEffect(() => {
    let here = true;
    setRows([]);
    [0, 1, 2, 3, 4].forEach(async (m) => {
      const got = await ask<"survey">({ do: "survey", level, method: m, runs: RUNS, seed: 7 });
      if (!here) return;
      const [tried = 1, passed = 0] = got;
      const mean = (sum = 0) => (passed ? sum / passed : 0);
      setRows((old) => {
        const next = [...old];
        next[m] = { pass: (passed / tried) * 100, stops: mean(got[7]), decoys: mean(got[8]) };
        return next;
      });
    });
    return () => {
      here = false;
    };
  }, [level]);
  return (
    <section className="panel">
      <h2>{t.title}</h2>
      <p>{t.about(words.levels[level] ?? "", RUNS)}</p>
      <table className="compare">
        <thead>
          <tr>
            <th>{t.method}</th>
            {MEASURES.map((m) => (
              <th key={m.key}>{t[m.key]}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {words.methods.map((m, i) => (
            <tr key={i} data-on={i === method}>
              <th scope="row">
                <button type="button" onClick={() => onPick(i)}>
                  {m.name}
                </button>
              </th>
              {MEASURES.map((k) => {
                const top = Math.max(1e-6, ...rows.map((r) => r?.[k.key] ?? 0));
                const v = rows[i]?.[k.key];
                return (
                  <td key={k.key}>
                    {v === undefined ? (
                      <i className="wait" />
                    ) : (
                      <span>
                        <em style={{ width: `${(v / top) * 100}%` }} />
                        <b>
                          {v.toFixed(k.digits)}
                          {k.unit}
                        </b>
                      </span>
                    )}
                  </td>
                );
              })}
            </tr>
          ))}
        </tbody>
      </table>
    </section>
  );
}
