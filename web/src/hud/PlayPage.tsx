// แผงควบคุมบนฉาก
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Dices, Lightbulb, RotateCcw, Undo2 } from "lucide-react";
import { type RefObject, useState } from "react";
import type { GameApi } from "../lib/useGame";
import { LEVELS } from "../lib/words";
import { Ice } from "../ui/Ice";
import { Dock } from "./Dock";
import { Logo } from "./Logo";
import { Result } from "./Result";
import { Ticket } from "./Ticket";

const PAD = [
  [3, ArrowLeft, "ไถลไปทางซ้าย"],
  [0, ArrowUp, "ไถลขึ้น"],
  [2, ArrowDown, "ไถลลง"],
  [1, ArrowRight, "ไถลไปทางขวา"],
] as const;

type Props = {
  game: GameApi;
  hole: RefObject<HTMLDivElement | null>;
  nav: React.ReactNode;
  onDeal: (level: number) => void;
};

export function PlayPage({ game, hole, nav, onDeal }: Props) {
  const { view } = game;
  const [full, setFull] = useState(false);
  const level = view?.level ?? 0;
  return (
    <div className="play">
      <Logo />
      <nav className="nav" aria-label="หน้าอื่น">
        {nav}
      </nav>
      <div className="hole" ref={hole} />
      {view && <Dock view={view} />}
      <div className="side">
        {view?.ending ? (
          <Result
            key={`${view.map.code}-${view.ending}-${view.presses}`}
            view={view}
            onNext={() => onDeal(level)}
            onAgain={game.restart}
            onUndo={game.undo}
          />
        ) : (
          <>
            <div className="levels" role="group" aria-label="ระดับความยาก">
              {LEVELS.map((l, i) => (
                <Ice key={l.name} cap data-cue="none" aria-pressed={i === level} onClick={() => onDeal(i)}>
                  {l.name}
                  <small>
                    {l.side} × {l.side}
                  </small>
                </Ice>
              ))}
            </div>
            <div className="kit grid gap-3">
              <div className="tools">
                <Ice icon={Undo2} data-cue="none" keycap="Z" off={!view?.canUndo} onClick={game.undo}>
                  ย้อน
                </Ice>
                <Ice icon={RotateCcw} data-cue="none" keycap="R" off={!view?.presses} onClick={game.restart}>
                  เริ่มใหม่
                </Ice>
                <Ice icon={Lightbulb} data-cue="none" keycap="H" off={!view} onClick={game.hint}>
                  ใบ้
                </Ice>
                <Ice icon={Dices} data-cue="none" keycap="N" tone="fish" onClick={() => onDeal(level)}>
                  สุ่มแมพ
                </Ice>
              </div>
              {view && <Ticket map={view.map} onFull={() => setFull(true)} />}
              {full && (
                <p role="alert" className="m-0 rounded-lg border-3 border-ink bg-white px-3 py-1 text-sm font-bold">
                  เก็บแมพไม่สำเร็จ เบราว์เซอร์ไม่อนุญาตหรือพื้นที่เต็ม
                </p>
              )}
            </div>
          </>
        )}
      </div>
      <div className="pad" role="group" aria-label="ปุ่มทิศทาง">
        {!view?.ending &&
          PAD.map(([dir, Icon, label]) => (
            <Ice key={dir} icon={Icon} data-cue="none" tone="snow" aria-label={label} onClick={() => game.press(dir)} />
          ))}
      </div>
    </div>
  );
}
