// ฉากเกมอยู่ข้างหลังตลอด หน้าอื่นเป็นแผ่นน้ำแข็งที่ไถลเข้ามาทับ
import { ArrowLeft, Bookmark, FlaskConical } from "lucide-react";
import { type PointerEvent, useCallback, useEffect, useLayoutEffect, useRef, useState } from "react";
import { PlayPage } from "./hud/PlayPage";
import { Settings } from "./hud/Settings";
import { LabPage } from "./lab/LabPage";
import { useWords } from "./lib/lang";
import { go, markCode, type Page, useRoute } from "./lib/route";
import { boardIsUp, toggleMute } from "./lib/sound";
import { useGame } from "./lib/useGame";
import { MapsPage } from "./maps/MapsPage";
import type { Free } from "./scene/fitCamera";
import { useModels } from "./scene/models";
import { Stage } from "./scene/Stage";
import { Ice } from "./ui/Ice";
import { LangButton } from "./ui/LangButton";

const KEYS: Record<string, number> = {
  ArrowUp: 0,
  KeyW: 0,
  ArrowRight: 1,
  KeyD: 1,
  ArrowDown: 2,
  KeyS: 2,
  ArrowLeft: 3,
  KeyA: 3,
};
const DRAG = 24;
const LAST_LEVEL = "penguin-slide-level";

/** วัดที่ว่างของกระดานจากกล่องเปล่าในแผง */
function useFree(hole: React.RefObject<HTMLDivElement | null>): Free | null {
  const [free, setFree] = useState<Free | null>(null);
  useLayoutEffect(() => {
    const box = hole.current;
    if (!box) return;
    const measure = () => {
      const r = box.getBoundingClientRect();
      if (r.width > 40) setFree({ left: r.left, top: r.top, right: r.right, bottom: r.bottom });
    };
    const eye = new ResizeObserver(measure);
    eye.observe(box);
    addEventListener("resize", measure);
    measure();
    return () => {
      eye.disconnect();
      removeEventListener("resize", measure);
    };
  }, [hole]);
  return free;
}

/** หน้าที่กำลังไถลออก ยังต้องวาดอยู่จนพ้นจอ */
function useSheet(page: Page): { shown: Page; leaving: boolean } {
  const [shown, setShown] = useState(page);
  const leaving = page === "play" && shown !== "play";
  useEffect(() => {
    if (page !== "play") return setShown(page);
    const t = setTimeout(() => setShown("play"), 340);
    return () => clearTimeout(t);
  }, [page]);
  return { shown: page === "play" ? shown : page, leaving };
}

export function App() {
  const t = useWords();
  const route = useRoute();
  const game = useGame();
  const models = useModels();
  useEffect(() => {
    if (models) boardIsUp();
  }, [models]);
  const hole = useRef<HTMLDivElement>(null);
  const free = useFree(hole);
  const [snowing, setSnowing] = useState(true);
  const drag = useRef<[number, number] | null>(null);
  const { shown, leaving } = useSheet(route.page);
  const playing = route.page === "play";
  const { deal, openCode, press, view, undo, restart, hint, lost } = game;
  const openNow = view?.map.code;

  const onDeal = useCallback(
    (level: number) => {
      try {
        localStorage.setItem(LAST_LEVEL, String(level));
      } catch {
        // เบราว์เซอร์ไม่ให้เก็บ เล่นต่อได้ แค่จำระดับไม่ได้
      }
      void deal(level);
    },
    [deal],
  );

  // เปิดแมพตามรหัสในที่อยู่ ไม่มีรหัสก็สุ่มระดับที่เล่นล่าสุด
  useEffect(() => {
    if (!playing) return;
    if (route.code && route.code !== openNow) void openCode(route.code);
    else if (!route.code && !openNow) {
      let level = 0;
      try {
        level = Number(localStorage.getItem(LAST_LEVEL)) || 0;
      } catch {
        level = 0;
      }
      void deal(Math.min(3, Math.max(0, level)));
    }
    // ฟังเฉพาะตอนที่อยู่เปลี่ยน แมพที่เปลี่ยนจากปุ่มสุ่มเขียนที่อยู่เองข้างล่าง
    // oxlint-disable-next-line react-hooks/exhaustive-deps
  }, [playing, route.code]);
  useEffect(() => {
    if (playing && openNow) markCode("play", openNow);
    // oxlint-disable-next-line react-hooks/exhaustive-deps
  }, [view?.map]);

  useEffect(() => {
    if (!playing) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.ctrlKey || e.altKey || e.metaKey || (e.target instanceof HTMLInputElement && e.target.type === "text"))
        return;
      const dir = KEYS[e.code];
      if (dir !== undefined) {
        e.preventDefault();
        if (!e.repeat) press(dir);
      } else if (e.repeat) return;
      else if (e.code === "KeyZ") undo();
      else if (e.code === "KeyR") restart();
      else if (e.code === "KeyH") hint();
      else if (e.code === "KeyN") onDeal(view?.level ?? 0);
    };
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  }, [playing, press, undo, restart, hint, onDeal, view?.level]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      const typing = e.target instanceof HTMLInputElement && e.target.type === "text";
      if (e.code === "KeyM" && !e.repeat && !e.ctrlKey && !e.metaKey && !typing) toggleMute();
    };
    addEventListener("keydown", onKey);
    return () => removeEventListener("keydown", onKey);
  }, []);

  const onDown = (e: PointerEvent) => {
    drag.current = (e.target as Element).closest("button, a, input, .result") ? null : [e.clientX, e.clientY];
  };
  // ลากถึงระยะแล้วไถลทันที ไม่ต้องรอปล่อยนิ้ว
  const onMove = (e: PointerEvent) => {
    if (!drag.current || !playing) return;
    const [dx, dy] = [e.clientX - drag.current[0], e.clientY - drag.current[1]];
    if (Math.max(Math.abs(dx), Math.abs(dy)) < DRAG) return;
    drag.current = null;
    press(Math.abs(dx) > Math.abs(dy) ? (dx > 0 ? 1 : 3) : dy > 0 ? 2 : 0);
  };
  const stop = () => {
    drag.current = null;
  };

  const nav = (
    <>
      <Settings snowing={snowing} onSnow={() => setSnowing((v) => !v)} />
      <Ice tone="snow" icon={Bookmark} onClick={() => go("maps")}>
        {t.nav.maps}
      </Ice>
      <Ice tone="snow" icon={FlaskConical} onClick={() => go("lab", openNow)}>
        {t.nav.lab}
      </Ice>
      <LangButton />
    </>
  );
  const back = (
    <div className="flex gap-2">
      <LangButton />
      <Ice tone="fish" icon={ArrowLeft} onClick={() => go("play", openNow)}>
        {t.nav.back}
      </Ice>
    </div>
  );

  return (
    <div
      className="fixed inset-0 touch-none overflow-hidden select-none"
      onPointerDown={onDown}
      onPointerMove={onMove}
      onPointerUp={stop}
      onPointerCancel={stop}
    >
      <div inert={!playing} className="absolute inset-0">
        {models && view && free ? (
          <Stage game={game} models={models} free={free} snowing={snowing} asleep={!playing && !leaving} />
        ) : (
          <div className="mold" role="img" aria-label={t.loading}>
            <div>
              {Array.from({ length: 49 }, (_, i) => (
                <i key={i} style={{ "--i": (i % 7) + Math.floor(i / 7) } as React.CSSProperties} />
              ))}
            </div>
          </div>
        )}
        <PlayPage game={game} hole={hole} nav={nav} onDeal={onDeal} />
        {lost && playing && (
          <div role="alert" className="lost">
            {t.code.errors[lost] ?? t.code.errors.unknown}
            <Ice tone="fish" data-cue="none" onClick={() => onDeal(view?.level ?? 0)}>
              {t.play.dealNew}
            </Ice>
          </div>
        )}
      </div>
      {shown === "maps" && <MapsPage leaving={leaving} back={back} />}
      {shown === "lab" && <LabPage leaving={leaving} back={back} code={route.page === "lab" ? route.code : null} />}
    </div>
  );
}
