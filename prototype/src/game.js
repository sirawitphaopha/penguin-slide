/* ตัวเกม รับปุ่ม นิ้ว แป้นพิมพ์ แล้วสั่งสมองกับตัววาด */
(() => {
  const $ = (id) => document.getElementById(id), WAY = ['ขึ้น', 'ไปทางขวา', 'ลง', 'ไปทางซ้าย'];
  const cv = $('board'), ctx = cv.getContext('2d'), stage = $('stage'), card = $('card');
  const calm = matchMedia('(prefers-reduced-motion: reduce)');
  const store = { get(k, d) { try { return JSON.parse(localStorage.getItem('ice-' + k)) ?? d; } catch { return d; } }, set(k, v) { try { localStorage.setItem('ice-' + k, JSON.stringify(v)); } catch { /* โหมดไม่เก็บข้อมูล เล่นต่อได้ */ } } };
  let lv = Math.min(3, Math.max(0, store.get('level', 0) | 0)), wins = store.get('wins', [0, 0, 0, 0]);
  if (!Array.isArray(wins) || wins.length !== 4) wins = [0, 0, 0, 0];
  let L, pos, moves, hints, past, marks, anim, queued, tip, bump, bits, won, demo, ground;
  let size = 0, edge = 0, cell = 0, dpr = 1;
  const at = (p) => [edge + (p % L.n + .5) * cell, edge + (((p / L.n) | 0) + .5) * cell];

  function say(text, on = false) { $('note').textContent = text; $('note').classList.toggle('on', on); }
  function paint() {
    $('moves').textContent = moves; $('best').textContent = L.best; $('wins').textContent = wins[lv];
    document.querySelectorAll('.levels button').forEach((b, i) => b.setAttribute('aria-pressed', i === lv));
    $('undo').setAttribute('aria-disabled', won || !past.length); $('reset').setAttribute('aria-disabled', !moves); $('hint').setAttribute('aria-disabled', won);
  }
  function layout() {
    const s = Math.floor(Math.min(stage.clientWidth, stage.clientHeight));
    if (s < 40) return;
    size = s; dpr = Math.min(3, devicePixelRatio || 1); edge = Math.max(8, Math.round(size * .025)); cell = (size - edge * 2) / L.n;
    cv.width = cv.height = Math.round(size * dpr); cv.style.width = cv.style.height = size + 'px';
    ground = DRAW.ground(L, size, edge, cell, dpr);
  }
  function reset(keepHints) {
    pos = L.start; moves = 0; if (!keepHints) hints = 0; past = []; marks = []; anim = queued = tip = bump = demo = null; bits = []; won = false;
    card.hidden = true; paint(); say('ลากบนกระดานหรือกดลูกศร พาไปให้ถึงปลา');
  }
  function fresh() {
    L = ICE.make(ICE.LEVELS[lv]);
    for (let i = 0; i < 5; i++) { const o = ICE.make(ICE.LEVELS[lv]); if (o.stops > L.stops) L = o; } // เลือกด่านที่มีจุดหยุดให้คิดมากสุด
    reset(); layout();
  }
  function go(d) {
    if (won && !demo) return;
    if (demo && !demo.auto) return;
    if (anim) { if (!demo) queued = d; return; }
    const q = ICE.slide(L, pos, d); tip = null;
    if (q === pos) { bump = { d, t: performance.now() }; if (!demo) say('ทางนี้ติดอยู่ ไถลไม่ได้ ไม่นับครั้ง'); return; }
    const cells = Math.max(Math.abs(q % L.n - pos % L.n), Math.abs(((q / L.n) | 0) - ((pos / L.n) | 0)));
    anim = { from: pos, to: q, d, t: performance.now(), ms: calm.matches ? 1 : 110 + cells * 48 };
    if (!demo) { past.push(pos); moves++; say(''); paint(); }
  }
  function land() {
    const a = anim; anim = null; pos = a.to; marks.push([a.from, a.to]); if (marks.length > 14) marks.shift();
    const [x, y] = at(pos), [dx, dy] = ICE.DIRS[a.d];
    if (!calm.matches) for (let i = 0; i < 9; i++) bits.push({ x: x + dx * cell * .35, y: y + dy * cell * .35, u: (-dx + (Math.random() - .5) * 2.2) * cell * .0022, v: (-dy + (Math.random() - .5) * 2.2) * cell * .0022, t: performance.now(), r: cell * (.03 + Math.random() * .04) });
    if (demo) { demo.i++; if (pos === L.goal) setTimeout(endDemo, 700); else setTimeout(stepDemo, 260); return; }
    if (pos === L.goal) return finish();
    if (queued !== null) { const d = queued; queued = null; go(d); }
  }
  function finish() {
    won = true; queued = null; wins[lv]++; store.set('wins', wins); paint();
    const score = Math.floor(L.best / moves * 100);
    $('head').textContent = score === 100 ? 'ทางสั้นที่สุดพอดี' : 'ถึงปลาแล้ว'; $('score').textContent = score;
    $('detail').textContent = `กด ${moves} ครั้ง · สั้นที่สุด ${L.best} ครั้ง` + (hints ? ` · ใบ้ ${hints} ครั้ง` : '');
    card.classList.toggle('high', ((L.goal / L.n) | 0) >= L.n / 2); // การ์ดหลบไปฝั่งตรงข้ามกับปลา
    say(''); setTimeout(() => { if (won && !demo) { card.hidden = false; $('next').focus({ preventScroll: true }); } }, calm.matches ? 0 : 420);
  }
  function undo() { if (anim || won || !past.length) return; pos = past.pop(); marks.pop(); tip = null; paint(); say('ย้อนแล้ว ครั้งที่กดไปยังนับอยู่'); }
  function help() {
    if (anim || won) return; const d = ICE.hint(L, L.dist, pos); if (!tip) hints++; // กดใบ้ซ้ำที่เดิมนับครั้งเดียว
    tip = { d, to: ICE.slide(L, pos, d) }; say(`ใบ้ ไถล${WAY[d]} เหลืออีก ${L.dist.get(pos)} ครั้ง`, true);
  }
  function startDemo() { card.hidden = true; pos = L.start; marks = []; demo = { i: 0, auto: false }; say('กำลังแสดงทางสั้นที่สุด', true); setTimeout(stepDemo, 500); }
  function stepDemo() { if (!demo) return; demo.auto = true; go(ICE.hint(L, L.dist, pos)); if (demo) demo.auto = false; }
  function endDemo() { if (!demo) return; demo = null; say(''); card.hidden = false; $('next').focus({ preventScroll: true }); }

  function frame(t) {
    requestAnimationFrame(frame); if (!ground) return;
    ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.drawImage(ground, 0, 0); ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.lineCap = 'round';
    marks.forEach(([a, b], i) => { const [x, y] = at(a), [u, v] = at(b); ctx.strokeStyle = `rgba(70,130,175,${.12 + .3 * (i + 1) / marks.length})`; ctx.lineWidth = cell * .1; ctx.beginPath(); ctx.moveTo(x, y); ctx.lineTo(u, v); ctx.stroke(); });
    const [sx, sy] = at(L.start); ctx.strokeStyle = 'rgba(29,53,80,.4)'; ctx.lineWidth = Math.max(1.5, cell * .035); ctx.setLineDash([cell * .1, cell * .1]); ctx.beginPath(); ctx.arc(sx, sy, cell * .38, 0, 7); ctx.stroke(); ctx.setLineDash([]);
    const [gx, gy] = at(L.goal); if (!(pos === L.goal && !anim)) DRAW.fish(ctx, gx, gy, cell, calm.matches ? 0 : t);
    let [x, y] = at(pos), lean = [0, 0], d = -1, done = false;
    if (anim) {
      const k = Math.min(1, Math.max(0, (t - anim.t) / anim.ms)), e = 1 - (1 - k) ** 1.6, [ax, ay] = at(anim.from), [bx, by] = at(anim.to);
      x = ax + (bx - ax) * e; y = ay + (by - ay) * e; d = anim.d; done = k >= 1;
      ctx.strokeStyle = 'rgba(70,130,175,.42)'; ctx.lineWidth = cell * .1; ctx.beginPath(); ctx.moveTo(ax, ay); ctx.lineTo(x, y); ctx.stroke();
    } else if (bump) { const k = (t - bump.t) / 180; if (k >= 1) bump = null; else { const s = Math.sin(Math.max(0, k) * Math.PI); lean = [ICE.DIRS[bump.d][0] * s, ICE.DIRS[bump.d][1] * s]; } }
    if (tip) { const [u, v] = at(tip.to); DRAW.arrow(ctx, x, y, u, v, cell, calm.matches ? 0 : t); }
    DRAW.penguin(ctx, x, y, cell * .98, d, calm.matches ? 1000 : t, lean);
    bits = bits.filter((b) => t - b.t < 420);
    for (const b of bits) { const k = Math.max(0, t - b.t); ctx.globalAlpha = 1 - k / 420; DRAW.ell(ctx, b.x + b.u * k, b.y + b.v * k, b.r, b.r, '#ffffff'); } ctx.globalAlpha = 1;
    if (done) land();
  }

  const KEYS = { ArrowUp: 0, KeyW: 0, ArrowRight: 1, KeyD: 1, ArrowDown: 2, KeyS: 2, ArrowLeft: 3, KeyA: 3 };
  addEventListener('keydown', (e) => { // ใช้ตำแหน่งแป้น จึงกดได้แม้แป้นเป็นภาษาไทย
    if (e.ctrlKey || e.altKey || e.metaKey) return;
    if (e.code in KEYS) { e.preventDefault(); if (!e.repeat) go(KEYS[e.code]); return; }
    if (e.repeat || demo) return;
    if (e.code === 'KeyZ') undo(); else if (e.code === 'KeyR') { if (moves && !anim) reset(); } else if (e.code === 'KeyH') help(); else if (e.code === 'KeyN' && !anim) fresh();
  });
  let touch = null; // ลากนิ้วถึงระยะแล้วไถลทันที ไม่ต้องรอปล่อย
  stage.addEventListener('pointerdown', (e) => { if (!e.target.closest('button')) touch = [e.clientX, e.clientY]; });
  addEventListener('pointermove', (e) => {
    if (!touch) return; const x = e.clientX - touch[0], y = e.clientY - touch[1];
    if (Math.max(Math.abs(x), Math.abs(y)) < 24) return;
    touch = null; go(Math.abs(x) > Math.abs(y) ? (x > 0 ? 1 : 3) : (y > 0 ? 2 : 0));
  });
  for (const ev of ['pointerup', 'pointercancel']) addEventListener(ev, () => { touch = null; });
  for (const ev of ['gesturestart', 'gesturechange', 'gestureend']) document.addEventListener(ev, (e) => e.preventDefault(), { passive: false });
  const free = (fn) => () => { if (!anim && !demo) fn(); };
  document.querySelectorAll('.pad button').forEach((b) => b.addEventListener('click', () => go(+b.dataset.d)));
  document.querySelectorAll('.levels button').forEach((b, i) => b.addEventListener('click', free(() => { lv = i; store.set('level', lv); fresh(); })));
  $('undo').onclick = free(undo); $('hint').onclick = free(help); $('new').onclick = free(fresh); $('reset').onclick = free(() => { if (moves) reset(); });
  $('next').onclick = fresh; $('again').onclick = () => reset(); $('show').onclick = startDemo;
  fresh(); new ResizeObserver(layout).observe(stage); requestAnimationFrame(frame);
  window.__ice = { get state() { return { lv, pos, moves, hints, won, demo: !!demo, busy: !!anim, n: L.n, start: L.start, goal: L.goal, best: L.best, stops: L.stops, dirs: L && pos !== L.goal ? ICE.hint(L, L.dist, pos) : -1 }; } };
})();
