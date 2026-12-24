// รหัสของแมพนี้ คัดลอกหรือเก็บไว้เล่นอีก
import { Bookmark, BookmarkCheck, Check, Copy, X } from "lucide-react";
import { useEffect, useState } from "react";
import type { MapData } from "../lib/brain";
import { useWords } from "../lib/lang";
import { drop, keep, useSaved } from "../lib/saved";
import { play } from "../lib/sound";
import { Ice } from "../ui/Ice";

/** คัดลอกไปแล้วเป็นยังไง ว่างคือยังไม่ได้กด */
type Copied = "" | "yes" | "no";
export function useCopied(): [Copied, (text: string) => Promise<void>] {
  const [copied, setCopied] = useState<Copied>("");
  useEffect(() => {
    if (!copied) return;
    const t = setTimeout(() => setCopied(""), 1600);
    return () => clearTimeout(t);
  }, [copied]);
  const copy = async (text: string) => {
    try {
      // เว็บที่ไม่ใช่ https ไม่มีคลิปบอร์ดให้เลย และบางเบราว์เซอร์ไม่อนุญาต
      await navigator.clipboard.writeText(text);
      setCopied("yes");
    } catch {
      setCopied("no");
      play("wrong");
    }
  };
  return [copied, copy];
}
export const COPY_ICON = { "": Copy, yes: Check, no: X } as const;

export function Ticket({ map, onStored }: { map: MapData; onStored: (ok: boolean) => void }) {
  const t = useWords().code;
  const has = useSaved().some((m) => m.code === map.code);
  const [copied, copy] = useCopied();
  return (
    <div className="ticket">
      <output aria-label={t.label}>{map.code}</output>
      <Ice
        data-cue="copy"
        icon={COPY_ICON[copied]}
        aria-label={{ "": t.copy, yes: t.copied, no: t.copyFailed }[copied]}
        onClick={() => void copy(map.code)}
      />
      <Ice
        data-cue={has ? "tear" : "stamp"}
        icon={has ? BookmarkCheck : Bookmark}
        aria-label={has ? t.drop : t.keep}
        aria-pressed={has}
        onClick={() => onStored(has ? drop(map.code) : keep(map))}
      />
    </div>
  );
}
