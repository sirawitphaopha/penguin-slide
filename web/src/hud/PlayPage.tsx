// แผงควบคุมบนฉาก
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUp, Dices, Lightbulb, RotateCcw, Undo2 } from "lucide-react";
import { type RefObject, useState } from "react";
import type { GameApi } from "../lib/useGame";
import { useWords } from "../lib/lang";
import { SIDES } from "../lib/words";
import { Ice } from "../ui/Ice";
import { Dock } from "./Dock";
import { Logo } from "./Logo";
import { Result } from "./Result";
import { Ticket } from "./Ticket";

const PAD = [
  [3, ArrowLeft],
  [0, ArrowUp],
  [2, ArrowDown],
  [1, ArrowRight],
] as const;

type Props = {
  game: GameApi;
  hole: RefObject<HTMLDivElement | null>;
  nav: React.ReactNode;
  onDeal: (level: number) => void;
};

export function PlayPage({ game, hole, nav, onDeal }: Props) {
  const t = useWords();
  const { view } = game;
  const [full, setFull] = useState(false);
  const level = view?.level ?? 0;
  return (
    <div className="play">
      <Logo />
      <nav className="nav" aria-label={t.nav.label}>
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
            <div className="levels" role="group" aria-label={t.play.levels}>
              {SIDES.map((side, i) => (
                <Ice key={side} cap data-cue="none" aria-pressed={i === level} onClick={() => onDeal(i)}>
                  {t.levels[i]}
                  <small>
                    {side} × {side}
                  </small>
                </Ice>
              ))}
            </div>
            <div className="kit grid gap-3">
              <div className="tools">
                <Ice icon={Undo2} data-cue="none" keycap="Z" off={!view?.canUndo} onClick={game.undo}>
                  {t.play.undo}
                </Ice>
                <Ice icon={RotateCcw} data-cue="none" keycap="R" off={!view?.presses} onClick={game.restart}>
                  {t.play.restart}
                </Ice>
                <Ice icon={Lightbulb} data-cue="none" keycap="H" off={!view} onClick={game.hint}>
                  {t.play.hint}
                </Ice>
                <Ice icon={Dices} data-cue="none" keycap="N" tone="fish" onClick={() => onDeal(level)}>
                  {t.play.deal}
                </Ice>
              </div>
              {view && <Ticket map={view.map} onStored={(ok) => setFull(!ok)} />}
              {full && (
                <p role="alert" className="m-0 rounded-lg border-3 border-ink bg-white px-3 py-1 text-sm font-bold">
                  {t.storageFull}
                </p>
              )}
            </div>
          </>
        )}
      </div>
      <div className="pad" role="group" aria-label={t.play.pad}>
        {!view?.ending &&
          PAD.map(([dir, Icon]) => (
            <Ice
              key={dir}
              icon={Icon}
              data-cue="none"
              tone="snow"
              aria-label={t.play.slide[dir]}
              onClick={() => game.press(dir)}
            />
          ))}
      </div>
    </div>
  );
}
