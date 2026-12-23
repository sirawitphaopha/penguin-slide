// แปลงสมอง Rust เป็น WebAssembly แล้ววางไว้ที่ web/src/wasm
//   node scripts/build-wasm.mjs
import { execFileSync } from "node:child_process";
import { homedir } from "node:os";
import { delimiter, dirname, join } from "node:path";
import { statSync } from "node:fs";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const env = { ...process.env, PATH: join(homedir(), ".cargo", "bin") + delimiter + process.env.PATH };
const run = (cmd, args) => execFileSync(cmd, args, { cwd: root, env, stdio: "inherit" });

run("cargo", ["build", "--release", "--target", "wasm32-unknown-unknown", "-p", "slide-wasm"]);
const out = join(root, "web", "src", "wasm");
run("wasm-bindgen", [
  "--target", "web", "--out-dir", out, "--out-name", "slide",
  join(root, "target", "wasm32-unknown-unknown", "release", "slide_wasm.wasm"),
]);
console.log(`slide_bg.wasm ${Math.round(statSync(join(out, "slide_bg.wasm")).size / 1024)} KB`);
