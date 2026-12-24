// เบื้องหลังเกม ดูว่ารหัสหนึ่งรหัสกลายเป็นแมพได้ยังไง
import { Bookmark, BookmarkCheck, Dices, Pause, Play, SkipBack, StepBack, StepForward } from "lucide-react";
import { useCallback, useEffect, useState } from "react";
import { ask, brainReady, type TraceFacts } from "../lib/brain";
import { cleanCode } from "../lib/code";
import { useWords } from "../lib/lang";
import { go, markCode } from "../lib/route";
import { drop, keep, useSaved } from "../lib/saved";
import { play } from "../lib/sound";
import { SIDES } from "../lib/words";
import { CodeBox } from "../maps/CodeBox";
import { Ice } from "../ui/Ice";
import { Sheet } from "../ui/Sheet";
import { readCode } from "../wasm/slide";
import { Compare } from "./Compare";
import { LabBoard } from "./LabBoard";
import { Sieve } from "./Sieve";
import { Steps } from "./Steps";
import { useTimeline } from "./useTimeline";

type Recipe = { level: number; method: number; density: number };

function Choice({
  name,
  options,
  value,
  onPick,
}: {
  name: string;
  options: readonly string[];
  value: number;
  onPick: (i: number) => void;
}) {
  return (
    <fieldset className="choice">
      <legend>{name}</legend>
      {options.map((o, i) => (
        <button key={o} type="button" aria-pressed={i === value} onClick={() => onPick(i)}>
          {o}
        </button>
      ))}
    </fieldset>
  );
}

export function LabPage({ leaving, back, code }: { leaving: boolean; back: React.ReactNode; code: string | null }) {
  const words = useWords();
  const t = words.lab;
  const [trace, setTrace] = useState<TraceFacts | null>(null);
  const [recipe, setRecipe] = useState<Recipe>({ level: 0, method: 0, density: 0 });
  const [why, setWhy] = useState("");
  const [busy, setBusy] = useState(false);
  const time = useTimeline(trace);
  const saved = useSaved();
  // เสียงของแต่ละขั้น หินตก หนามผุด ไล่ทางเสียงสูงขึ้นตามวง
  const beat = time.moment;
  useEffect(() => {
    if (!beat || leaving) return;
    if (beat.phase === "rocks" && beat.done) play("rock", { gain: 0.7 });
    if (beat.phase === "dangers") play("danger", { gain: 0.8 });
    if (beat.phase === "search") play("ping", { variant: beat.done });
    if (beat.phase === "answer") play("ping", { variant: beat.done + 5, gain: 1.3 });
  }, [beat, leaving]);
  const has = saved.some((m) => m.code === trace?.code);

  const show = useCallback(async (text: string) => {
    setBusy(true);
    setWhy("");
    try {
      await brainReady;
      const clean = cleanCode(text);
      if ("why" in clean) throw new Error(clean.why);
      const { code } = clean;
      const [level = 0, method = 0, density = 0] = readCode(code);
      const got = await ask<"trace">({ do: "trace", code });
      setRecipe({ level, method, density });
      setTrace(got);
      if (location.hash.startsWith("#/lab")) markCode("lab", code);
    } catch (e) {
      setWhy(e instanceof Error ? e.message : "failed");
    }
    setBusy(false);
  }, []);
  const deal = useCallback(
    async (r: Recipe) => {
      setRecipe(r);
      setBusy(true);
      const map = await ask<"random">({ do: "random", ...r });
      if (map) return show(map.code);
      setBusy(false);
      setWhy("none");
    },
    [show],
  );
  useEffect(() => {
    if (code) void show(code);
    else void deal({ level: 0, method: 0, density: 0 });
    // เปิดหน้าครั้งแรกเท่านั้น หลังจากนั้นปุ่มในหน้านี้เป็นคนเปลี่ยน
    // oxlint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const onKeep = async () => {
    if (!trace) return;
    if (has) return void drop(trace.code);
    const map = await ask<"make">({ do: "make", code: trace.code });
    if (map && !keep(map)) setWhy("full");
  };

  const side = SIDES[recipe.level] ?? 7;
  const ready = trace && time.moment && trace.chosen.tiles.length === side * side;
  return (
    <Sheet title={t.title} leaving={leaving} back={back} from="-104%">
      <div className="lab">
        <div className="lab-top">
          <section className="bench">
            <div className="bench-board" data-busy={busy}>
              {ready && time.moment ? (
                <LabBoard trace={trace} side={side} moment={time.moment} />
              ) : (
                <div className="wait" />
              )}
            </div>
            <input
              type="range"
              className="slide"
              min={0}
              max={Math.max(0, time.last)}
              value={time.at}
              aria-label={t.timeline}
              style={{ "--k": time.last > 0 ? time.at / time.last : 0 } as React.CSSProperties}
              onChange={(e) => time.seek(Number(e.target.value))}
            />
            <div className="bench-keys">
              <Ice tone="snow" icon={SkipBack} aria-label={t.first} onClick={() => time.seek(0)} />
              <Ice tone="snow" icon={StepBack} aria-label={t.before} onClick={() => time.seek(time.at - 1)} />
              <Ice tone="fish" icon={time.playing ? Pause : Play} onClick={time.toggle}>
                {time.playing ? t.pause : t.play}
              </Ice>
              <Ice tone="snow" icon={StepForward} aria-label={t.after} onClick={() => time.seek(time.at + 1)} />
              <Ice
                tone="snow"
                aria-label={t.speed(time.speed)}
                onClick={() => time.setSpeed((s) => (s >= 4 ? 1 : s * 2))}
              >
                {t.times(time.speed)}
              </Ice>
            </div>
          </section>
          <section className="recipe">
            <div className="recipe-code">
              <output aria-label={words.code.label}>{trace?.code ?? "0000-0000"}</output>
              <Ice tone="fish" icon={Play} off={!trace} onClick={() => trace && go("play", trace.code)}>
                {t.playThis}
              </Ice>
              <Ice
                data-cue={has ? "tear" : "stamp"}
                icon={has ? BookmarkCheck : Bookmark}
                aria-pressed={has}
                off={!trace}
                onClick={() => void onKeep()}
              >
                {has ? t.kept : t.keep}
              </Ice>
            </div>
            {why && (
              <p role="alert" className="why">
                {why === "full" ? words.storageFull : (words.code.errors[why] ?? t.failed)}
              </p>
            )}
            {trace && <Steps trace={trace} time={time} />}
          </section>
          <section className="panel mixer">
            <h2>{t.make}</h2>
            <Choice
              name={t.level}
              options={words.levels}
              value={recipe.level}
              onPick={(level) => void deal({ ...recipe, level })}
            />
            <Choice
              name={t.method}
              options={[t.anyMethod, ...words.methods.map((m) => m.name)]}
              value={recipe.method}
              onPick={(method) => void deal({ ...recipe, method })}
            />
            <Choice
              name={t.density}
              options={words.densities}
              value={recipe.density}
              onPick={(density) => void deal({ ...recipe, density })}
            />
            <Ice tone="fish" cap icon={Dices} off={busy} onClick={() => void deal(recipe)}>
              {t.dealThis}
            </Ice>
            <CodeBox action={t.see} onCode={(c) => void show(c)} />
          </section>
        </div>
        {trace && <Sieve trace={trace} />}
        <Compare
          level={recipe.level}
          method={trace?.method ?? -1}
          onPick={(m) => void deal({ ...recipe, method: m + 1 })}
        />
      </div>
    </Sheet>
  );
}
