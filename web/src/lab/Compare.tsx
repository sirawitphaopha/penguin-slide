// เทียบวิธีวางหินห้าแบบ สุ่มเท่ากันแล้วนับ กดแถวเพื่อสร้างแมพด้วยวิธีนั้น
import { useEffect, useState } from "react";
import { ask } from "../lib/brain";
import { LEVELS, METHODS } from "../lib/words";

const RUNS = 400;
type Row = { pass: number; stops: number; decoys: number };
const MEASURES = [
  { key: "pass", name: "ผ่านเกณฑ์", unit: "%", digits: 1 },
  { key: "stops", name: "จุดหยุดเฉลี่ย", unit: "", digits: 0 },
  { key: "decoys", name: "ทางลวงเฉลี่ย", unit: "", digits: 1 },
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
  const [rows, setRows] = useState<(Row | null)[]>([]);
  useEffect(() => {
    let here = true;
    setRows([]);
    METHODS.forEach(async (_, m) => {
      const t = await ask<"survey">({ do: "survey", level, method: m, runs: RUNS, seed: 7 });
      if (!here) return;
      const [tried = 1, passed = 0] = t;
      const mean = (sum = 0) => (passed ? sum / passed : 0);
      setRows((old) => {
        const next = [...old];
        next[m] = { pass: (passed / tried) * 100, stops: mean(t[7]), decoys: mean(t[8]) };
        return next;
      });
    });
    return () => {
      here = false;
    };
  }, [level]);
  return (
    <section className="panel">
      <h2>วิธีวางหินห้าแบบ</h2>
      <p>
        ระดับ{LEVELS[level]?.name} สุ่มวิธีละ {RUNS} แผ่นเท่ากัน กดแถวไหน ได้แมพจากวิธีนั้น
      </p>
      <table className="compare">
        <thead>
          <tr>
            <th>วิธี</th>
            {MEASURES.map((m) => (
              <th key={m.key}>{m.name}</th>
            ))}
          </tr>
        </thead>
        <tbody>
          {METHODS.map((m, i) => (
            <tr key={m.name} data-on={i === method}>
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
