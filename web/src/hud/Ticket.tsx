// รหัสของแมพนี้ คัดลอกหรือเก็บไว้เล่นอีก
import { Bookmark, BookmarkCheck, Check, Copy } from "lucide-react";
import { useEffect, useState } from "react";
import type { MapData } from "../lib/brain";
import { drop, keep, useSaved } from "../lib/saved";
import { Ice } from "../ui/Ice";

export function useCopied(): [boolean, (text: string) => void] {
  const [copied, setCopied] = useState(false);
  useEffect(() => {
    if (!copied) return;
    const t = setTimeout(() => setCopied(false), 1600);
    return () => clearTimeout(t);
  }, [copied]);
  return [copied, (text) => void navigator.clipboard.writeText(text).then(() => setCopied(true))];
}

export function Ticket({ map, onFull }: { map: MapData; onFull: () => void }) {
  const has = useSaved().some((m) => m.code === map.code);
  const [copied, copy] = useCopied();
  return (
    <div className="ticket">
      <output aria-label="รหัสแมพ">{map.code}</output>
      <Ice
        data-cue="copy"
        icon={copied ? Check : Copy}
        aria-label={copied ? "คัดลอกแล้ว" : "คัดลอกรหัสแมพ"}
        onClick={() => copy(map.code)}
      />
      <Ice
        data-cue={has ? "tear" : "stamp"}
        icon={has ? BookmarkCheck : Bookmark}
        aria-label={has ? "นำแมพนี้ออกจากที่เก็บ" : "เก็บแมพนี้"}
        aria-pressed={has}
        onClick={() => {
          if (!(has ? drop(map.code) : keep(map))) onFull();
        }}
      />
    </div>
  );
}
