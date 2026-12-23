/* สมองเกมน้ำแข็ง ไม่แตะหน้าจอ ย้ายไปเขียนเป็น Rust ได้ตรง ๆ */
const ICE = (() => {
  const DIRS = [[0, -1], [1, 0], [0, 1], [-1, 0]]; // ขึ้น ขวา ลง ซ้าย
  const LEVELS = [
    { key: 'easy', name: 'ง่าย', n: 7, rocks: [7, 10], len: [4, 5] },
    { key: 'mid', name: 'ปานกลาง', n: 9, rocks: [12, 17], len: [6, 8] },
    { key: 'hard', name: 'ยาก', n: 11, rocks: [17, 25], len: [9, 11] },
    { key: 'max', name: 'ยากมาก', n: 13, rocks: [22, 34], len: [12, 18] },
  ];
  // ไถลจากช่อง p ไปทิศ d จนชนหินหรือขอบ ผ่านปลาแล้วหยุดที่ปลา
  function slide(L, p, d) {
    const [dx, dy] = DIRS[d], n = L.n;
    let x = p % n, y = (p / n) | 0;
    for (;;) {
      const u = x + dx, v = y + dy;
      if (u < 0 || v < 0 || u >= n || v >= n || L.rock[v * n + u]) break;
      x = u; y = v;
      if (y * n + x === L.goal) break;
    }
    return y * n + x;
  }
  // ระยะสั้นสุดจากทุกจุดหยุดไปถึงปลา คืน null ถ้ามีจุดที่ติดแล้วไปต่อไม่ได้
  function solve(L) {
    const seen = new Set([L.start]), list = [L.start], back = new Map();
    for (let i = 0; i < list.length; i++) {
      const p = list[i];
      if (p === L.goal) continue;
      for (let d = 0; d < 4; d++) {
        const q = slide(L, p, d);
        if (q === p) continue;
        if (!back.has(q)) back.set(q, []);
        back.get(q).push(p);
        if (!seen.has(q)) { seen.add(q); list.push(q); }
      }
    }
    if (!seen.has(L.goal)) return null;
    const dist = new Map([[L.goal, 0]]), queue = [L.goal];
    for (let i = 0; i < queue.length; i++)
      for (const p of back.get(queue[i]) || [])
        if (!dist.has(p)) { dist.set(p, dist.get(queue[i]) + 1); queue.push(p); }
    return { dist, stops: list.length, stuck: list.length - dist.size, best: dist.get(L.start) };
  }
  // ทิศที่ควรไปต่อจากช่อง p ตามทางสั้นสุด
  function hint(L, dist, p) {
    for (let d = 0; d < 4; d++) {
      const q = slide(L, p, d);
      if (q !== p && dist.get(q) === dist.get(p) - 1) return d;
    }
    return -1;
  }
  function candidate(cfg, rnd) {
    const { n } = cfg, rock = new Uint8Array(n * n), pick = () => (rnd() * n * n) | 0;
    let want = cfg.rocks[0] + ((rnd() * (cfg.rocks[1] - cfg.rocks[0] + 1)) | 0);
    while (want) { const p = pick(); if (!rock[p]) { rock[p] = 1; want--; } }
    let start, goal;
    do start = pick(); while (rock[start]);
    do goal = pick(); while (rock[goal] || goal === start);
    return { n, rock, start, goal };
  }
  // สุ่มไปเรื่อย ๆ จนได้ด่านที่มีทางออก ไม่มีจุดติดตาย และยากตามระดับ
  function make(cfg, rnd = Math.random) {
    for (let tries = 1; ; tries++) {
      const L = candidate(cfg, rnd), s = solve(L);
      if (!s || s.stuck || s.best < cfg.len[0] || s.best > cfg.len[1]) continue;
      return Object.assign(L, { dist: s.dist, best: s.best, stops: s.stops, tries });
    }
  }
  return { DIRS, LEVELS, slide, solve, hint, make };
})();
if (typeof module !== 'undefined') module.exports = ICE;
