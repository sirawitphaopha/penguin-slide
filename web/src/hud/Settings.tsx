// กล่องตั้งค่า เพลง เสียงประกอบ หิมะ กางจากปุ่ม วัดที่ว่างบนจอก่อนทุกครั้ง
import { Music, SlidersHorizontal, Snowflake, Volume2 } from "lucide-react";
import { type CSSProperties, useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { createPortal } from "react-dom";
import { useWords } from "../lib/lang";
import { play, setVolumes, useVolumes } from "../lib/sound";
import { Ice } from "../ui/Ice";

const EDGE = 8;
type Place = { left: number; top: number; max: number };

/** ล่างพอกางลง ไม่พอดูข้างบน ไม่พอทั้งคู่เอาฝั่งที่กว้างกว่าแล้วเลื่อนในกล่อง */
function placeOf(button: DOMRect, wide: number, tall: number): Place {
  const below = innerHeight - EDGE - button.bottom - 10;
  const above = button.top - 10 - EDGE;
  const up = tall > below && above > below;
  const max = Math.max(160, up ? above : below);
  return {
    left: Math.min(innerWidth - EDGE - wide, Math.max(EDGE, button.right - wide)),
    top: up ? button.top - 10 - Math.min(tall, max) : button.bottom + 10,
    max,
  };
}

function Slider({ id, name, value, onPick }: { id: string; name: string; value: number; onPick: (v: number) => void }) {
  return (
    <input
      id={id}
      type="range"
      className="slide"
      min={0}
      max={100}
      step={5}
      value={Math.round(value * 100)}
      aria-label={name}
      style={{ "--k": value } as CSSProperties}
      onChange={(e) => onPick(Number(e.target.value) / 100)}
    />
  );
}

export function Settings({ snowing, onSnow }: { snowing: boolean; onSnow: () => void }) {
  const t = useWords();
  const [open, setOpen] = useState(false);
  const [place, setPlace] = useState<Place | null>(null);
  const button = useRef<HTMLButtonElement | null>(null);
  const box = useRef<HTMLDivElement>(null);
  const { music, effects } = useVolumes();
  const close = useCallback(() => setOpen(false), []);

  useLayoutEffect(() => {
    if (!open) return setPlace(null);
    const measure = () => {
      const b = button.current?.getBoundingClientRect();
      const p = box.current;
      if (b && p) setPlace(placeOf(b, p.offsetWidth, p.scrollHeight + 6));
    };
    measure();
    addEventListener("resize", measure);
    return () => removeEventListener("resize", measure);
  }, [open]);

  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => e.key === "Escape" && close();
    const onDown = (e: PointerEvent) => {
      const t = e.target as Node;
      if (!box.current?.contains(t) && !button.current?.contains(t)) close();
    };
    addEventListener("keydown", onKey);
    document.addEventListener("pointerdown", onDown, true);
    return () => {
      removeEventListener("keydown", onKey);
      document.removeEventListener("pointerdown", onDown, true);
    };
  }, [open, close]);

  return (
    <>
      <Ice
        tone="snow"
        icon={SlidersHorizontal}
        aria-expanded={open}
        onClick={(e) => {
          button.current = e.currentTarget;
          setOpen((o) => !o);
        }}
      >
        {t.nav.settings}
      </Ice>
      {open &&
        createPortal(
          <div
            ref={box}
            className="settings"
            role="dialog"
            aria-label={t.nav.settings}
            style={place ? { left: place.left, top: place.top, maxHeight: place.max } : { visibility: "hidden" }}
          >
            <label htmlFor="vol-music">
              <Music aria-hidden />
              {t.settings.music}
              <b>{music ? Math.round(music * 100) : t.settings.off}</b>
            </label>
            <Slider
              id="vol-music"
              name={t.settings.musicVolume}
              value={music}
              onPick={(v) => setVolumes({ music: v })}
            />
            <label htmlFor="vol-effects">
              <Volume2 aria-hidden />
              {t.settings.effects}
              <b>{effects ? Math.round(effects * 100) : t.settings.off}</b>
            </label>
            <Slider
              id="vol-effects"
              name={t.settings.effectsVolume}
              value={effects}
              onPick={(v) => {
                setVolumes({ effects: v });
                play("press");
              }}
            />
            <Ice icon={Snowflake} aria-pressed={snowing} onClick={onSnow}>
              {snowing ? t.settings.snowOn : t.settings.snowOff}
            </Ice>
            <p>{t.settings.mute}</p>
          </div>,
          document.body,
        )}
    </>
  );
}
