# คำสั่งของเกมเพนกวินไถลน้ำแข็ง
set windows-shell := ["powershell.exe", "-NoProfile", "-Command"]

# รายชื่อคำสั่ง
default:
    @just --list

# ทุกอย่างที่ต้องผ่านก่อน commit
check: guard fmt clippy test ui

# ห้ามมี unwrap expect unsafe และป้ายยกเว้นนอกเทส
guard:
    node scripts/check-rust-guard.mjs

# ตรวจการจัดบรรทัด
fmt:
    cargo fmt --check

# จับโค้ดน่าสงสัย คำเตือนเดียวก็ไม่ผ่าน
clippy:
    cargo clippy --all-targets -- -D warnings

# ข้อทดสอบของสมองเกม
test:
    cargo test --release

# แปลง WASM เช็กชนิดข้อมูล แล้วสร้างหน้าเว็บ
ui: wasm
    cd web; npm run build

# ตัวตรวจหน้าจอ เปิด http://127.0.0.1:3901/check.html ในโครม แล้วดูผลบนหน้านั้น
check-ui:
    cd web; npm run check
    cd web; npx vite preview --mode check --outDir dist-check --port 3901

# แปลงสมอง Rust เป็น WebAssembly
wasm:
    node scripts/build-wasm.mjs

# เปิดเกมตัวที่สร้างจริง http://127.0.0.1:3900
play: ui
    cd web; npx vite preview

# วัดความเร็วการสุ่มด่านทุกระดับทุกวิธี
probe:
    cargo run --release --example probe
