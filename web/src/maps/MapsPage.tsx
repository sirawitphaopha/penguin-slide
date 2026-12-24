// แมพที่เก็บไว้ หน้าตาเหมือนแสตมป์ติดสมุด
import { Play, Trash2 } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { COPY_ICON, useCopied } from "../hud/Ticket";
import { unpack } from "../lib/board";
import { useWords } from "../lib/lang";
import { go } from "../lib/route";
import { drop, type SavedMap, useSaved } from "../lib/saved";
import { Ice } from "../ui/Ice";
import { MiniMap } from "../ui/MiniMap";
import { Sheet } from "../ui/Sheet";
import { readCode } from "../wasm/slide";
import { CodeBox } from "./CodeBox";

function levelOf(code: string): number {
  try {
    return readCode(code)[0] ?? -1;
  } catch {
    return -1;
  }
}

function Stamp({ map, index }: { map: SavedMap; index: number }) {
  const t = useWords();
  const plan = useMemo(() => unpack(map.data), [map.data]);
  const [copied, copy] = useCopied();
  const [asking, setAsking] = useState(false);
  useEffect(() => {
    if (!asking) return;
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && setAsking(false);
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  }, [asking]);
  return (
    <li className="stamp" style={{ "--i": index, "--tilt": `${((index * 37) % 5) - 2}deg` } as React.CSSProperties}>
      <div className="stamp-paper">
        <MiniMap plan={plan} label={t.maps.picture(map.code)} />
        <strong>{map.code}</strong>
        <span>
          {t.levels[levelOf(map.code)]} {plan.side} × {plan.side}
        </span>
        {asking ? (
          <div className="stamp-ask" role="alertdialog" aria-label={t.maps.confirm(map.code)}>
            <p>{t.maps.ask}</p>
            <Ice tone="buoy" data-cue="tear" onClick={() => drop(map.code)}>
              {t.maps.yes}
            </Ice>
            <Ice tone="snow" onClick={() => setAsking(false)}>
              {t.maps.no}
            </Ice>
          </div>
        ) : (
          <div className="stamp-row">
            <Ice tone="fish" icon={Play} onClick={() => go("play", map.code)}>
              {t.maps.play}
            </Ice>
            <Ice
              tone="snow"
              data-cue="copy"
              icon={COPY_ICON[copied]}
              aria-label={{ "": t.code.copyOf(map.code), yes: t.code.copied, no: t.code.copyFailed }[copied]}
              onClick={() => void copy(map.code)}
            />
            <Ice
              className="ice-remove"
              tone="snow"
              icon={Trash2}
              aria-label={t.maps.remove(map.code)}
              onClick={() => setAsking(true)}
            />
          </div>
        )}
      </div>
    </li>
  );
}

export function MapsPage({ leaving, back }: { leaving: boolean; back: React.ReactNode }) {
  const t = useWords().maps;
  const maps = useSaved();
  return (
    <Sheet title={t.title} leaving={leaving} back={back} from="104%">
      <CodeBox action={t.open} onCode={(code) => go("play", code)} />
      {maps.length ? (
        <ul className="stamps">
          {maps.map((m, i) => (
            <Stamp key={m.code} map={m} index={i} />
          ))}
        </ul>
      ) : (
        <p className="empty">{t.empty}</p>
      )}
    </Sheet>
  );
}
