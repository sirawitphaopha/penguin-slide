// ช่องใส่รหัสแมพ บอกทันทีว่าผิดตรงไหน
import { ArrowRight } from "lucide-react";
import { type FormEvent, useState } from "react";
import { useWords } from "../lib/lang";
import { play } from "../lib/sound";
import { Ice } from "../ui/Ice";
import { readCode, writeCode } from "../wasm/slide";

/** ข้อความที่พิมพ์ แปลงเป็นรหัสที่ถูกรูปแบบ หรือชื่อของความผิด ดูคำบนจอที่ text code.errors */
export function cleanCode(text: string): { code: string } | { why: string } {
  try {
    const [level = 0, method = 0, density = 0, seed = 0] = readCode(text);
    return { code: writeCode(level, method, density, seed) };
  } catch (e) {
    return { why: e instanceof Error ? e.message : "unreadable" };
  }
}

export function CodeBox({ action, onCode }: { action: string; onCode: (code: string) => void }) {
  const t = useWords().code;
  const [text, setText] = useState("");
  const [why, setWhy] = useState("");
  const submit = (e?: FormEvent) => {
    e?.preventDefault();
    const got = cleanCode(text);
    if ("why" in got) {
      play("wrong");
      return setWhy(got.why);
    }
    setWhy("");
    setText("");
    onCode(got.code);
  };
  return (
    <form className="codebox" onSubmit={submit}>
      <label htmlFor="code">{t.label}</label>
      <div>
        <input
          id="code"
          value={text}
          placeholder="K7QF-2M9P"
          maxLength={16}
          autoComplete="off"
          autoCapitalize="characters"
          spellCheck={false}
          aria-invalid={!!why}
          aria-describedby="code-why"
          onChange={(e) => {
            play("hover", { gain: 1.6 });
            setText(e.target.value);
            setWhy("");
          }}
        />
        <Ice tone="fish" icon={ArrowRight} onClick={() => submit()}>
          {action}
        </Ice>
      </div>
      <p id="code-why" role="alert">
        {why && (t.errors[why] ?? t.unreadable)}
      </p>
    </form>
  );
}
