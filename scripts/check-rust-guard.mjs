// ตัวตรวจราวกั้น Rust ยกจากชั้นหนัง (สกิล rust-guardrails ข้อ 5) โปรเจกต์นี้ไม่มีรายการฐาน ทุกไฟล์ต้องสะอาด
//   node scripts/check-rust-guard.mjs
import { readFileSync, readdirSync, statSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const walk = (d) =>
  readdirSync(d).flatMap((f) => {
    const p = path.join(d, f);
    return statSync(p).isDirectory() ? walk(p) : p.endsWith(".rs") ? [p] : [];
  });
const isTest = (p) => /_tests\.rs$|[\\/]tests\.rs$|[\\/]tests[\\/][^\\/]+\.rs$/.test(p);
/** ตัดคอมเมนต์ สตริง และตัวอักษรเดี่ยวทิ้งก่อนนับ ไม่ให้คำในคอมเมนต์หรือข้อความนับเป็นโค้ด
    ต้องอ่านไล่จากต้นไฟล์ทีเดียว เดิมตัดสตริงก่อนแล้วค่อยตัดคอมเมนต์ เจอ r"\\?\" หรือเครื่องหมายคำพูดตัวเดียว
    ในคอมเมนต์กับ '"' แล้วข้ามโค้ดจริงไป นับตก 15 จุดใน 5 ไฟล์ (BUGS ข้อ 708) */
const TOKENS =
  /\/\/[^\n]*|\/\*[\s\S]*?\*\/|\b(?:b|c)?r(#*)"[\s\S]*?"\1|"(?:[^"\\]|\\[\s\S])*"|'(?:[^'\\\n]|\\(?:u\{[^}]*\}|x[0-9a-fA-F]{2}|.))'/g;
// ขึ้นบรรทัดใหม่ในของที่ตัดยังคงไว้ เลขบรรทัดที่รายงานจึงตรงกับไฟล์จริง
const strip = (t) =>
  t.replace(TOKENS, (m) => (m[0] === "/" ? "" : m[0] === "'" ? "' '" : '""') + "\n".repeat(m.split("\n").length - 1));
const count = (t, re) => (t.match(re) ?? []).length;

export function measure(text) {
  const t = strip(text);
  return {
    unwrap: count(t, /\.unwrap\(\)/g),
    expect: count(t, /\.expect\(/g),
    unsafe: count(t, /\bunsafe\s*(\{|fn\b|impl\b|extern\b)/g),
    allowFile: count(text, /^#!\[(allow|expect)\(/gm),
    // rustfmt แตกป้ายที่มี reason ยาวเป็นหลายบรรทัด และป้ายหนึ่งใส่หลายกฎได้ (BUGS ข้อ 840.4)
    allowLine: count(text, /^[ \t]*#\[(allow|expect)\(\s*(?:[\w:]+\s*,\s*)*?(clippy::|unsafe_code)/gm),
  };
}

const fail = [];
const cargo = readFileSync(path.join(ROOT, "Cargo.toml"), "utf8");
for (const k of ["unsafe_code", "unwrap_used", "expect_used"])
  if (!new RegExp(`^\\s*${k}\\s*=\\s*"(deny|forbid)"`, "m").test(cargo)) fail.push(`Cargo.toml ต้องมี ${k} = "deny"`);
let files = 0;
for (const p of walk(path.join(ROOT, "crates"))) {
  if (isTest(p)) continue;
  // ตัดโมดูลเทสท้ายไฟล์ออก clippy.toml ปล่อยให้เทสใช้ unwrap ได้
  const text = readFileSync(p, "utf8").replace(/\r\n/g, "\n").split(/^#\[cfg\(test\)\]\nmod tests/m)[0];
  files++;
  for (const [what, n] of Object.entries(measure(text))) if (n) fail.push(`${path.relative(ROOT, p)} ${what} ${n}`);
}
if (fail.length) console.log("❌ ราวกั้น Rust\n  " + fail.join("\n  "));
else console.log(`✅ ราวกั้น Rust ผ่าน ${files} ไฟล์`);
process.exit(fail.length ? 1 : 0);
