/* ตัววาด รับสถานะจากเกมแล้ววาด ไม่คิดกติกาเอง */
const DRAW = (() => {
  const TAU = Math.PI * 2;
  const noise = (p, k) => { const s = Math.sin(p * 127.1 + k * 311.7) * 43758.5453; return s - Math.floor(s); };
  function ell(c, x, y, rx, ry, fill, rot = 0) { c.fillStyle = fill; c.beginPath(); c.ellipse(x, y, rx, ry, rot, 0, TAU); c.fill(); }
  function blob(c, x, y, r, p, sy, fill) {
    c.fillStyle = fill; c.beginPath();
    for (let i = 0; i <= 9; i++) {
      const a = (i % 9) / 9 * TAU, k = r * (.88 + noise(p, i % 9) * .2);
      c[i ? 'lineTo' : 'moveTo'](x + Math.cos(a) * k, y + Math.sin(a) * k * sy);
    }
    c.closePath(); c.fill();
  }
  // พื้นน้ำแข็งกับหิน วาดครั้งเดียวต่อด่านเก็บไว้เป็นภาพ
  function ground(L, size, edge, cell, dpr) {
    const cv = document.createElement('canvas'), c = cv.getContext('2d');
    cv.width = cv.height = Math.round(size * dpr); c.scale(dpr, dpr);
    c.fillStyle = '#f4fafe'; c.fillRect(0, 0, size, size);
    const w = cell * L.n;
    c.fillStyle = '#9fc6dd'; c.fillRect(edge - 2, edge - 2, w + 4, w + 4);
    for (let p = 0; p < L.n * L.n; p++) {
      const x = edge + (p % L.n) * cell, y = edge + ((p / L.n) | 0) * cell;
      c.fillStyle = (p % L.n + ((p / L.n) | 0)) % 2 ? '#c3e4f5' : '#d2ecf9'; c.fillRect(x, y, cell + .5, cell + .5);
      if (noise(p, 40) > .62) {
        c.strokeStyle = 'rgba(255,255,255,.75)'; c.lineWidth = Math.max(1, cell * .03); c.beginPath();
        const u = x + cell * (.2 + noise(p, 41) * .4), v = y + cell * (.3 + noise(p, 42) * .4);
        c.moveTo(u, v); c.lineTo(u + cell * .22, v - cell * .14); c.stroke();
      }
    }
    for (let p = 0; p < L.n * L.n; p++) if (L.rock[p]) {
      const x = edge + (p % L.n + .5) * cell, y = edge + (((p / L.n) | 0) + .5) * cell;
      ell(c, x, y + cell * .3, cell * .44, cell * .17, 'rgba(40,85,120,.32)');
      blob(c, x, y + cell * .04, cell * .45, p, .9, '#4c6377');
      blob(c, x - cell * .04, y - cell * .02, cell * .37, p + 9, .84, '#6b8499');
      blob(c, x - cell * .01, y - cell * .17, cell * .32, p + 5, .56, '#ffffff');
    }
    return cv;
  }
  function fish(c, x, y, s, t) {
    ell(c, x, y + s * .06, s * .44, s * .36, '#7fb2cf'); ell(c, x, y + s * .06, s * .39, s * .31, '#12486e');
    const hop = Math.sin(t / 420) * s * .035;
    c.save(); c.translate(x, y - s * .03 + hop); c.rotate(-.3);
    c.fillStyle = '#ff8f2e'; c.beginPath(); c.moveTo(-s * .14, 0); c.lineTo(-s * .33, -s * .15); c.lineTo(-s * .29, s * .14); c.closePath(); c.fill();
    ell(c, s * .04, 0, s * .24, s * .14, '#ffa648'); ell(c, s * .02, s * .05, s * .17, s * .06, '#ffd29a');
    ell(c, s * .17, -s * .03, s * .03, s * .03, '#26170a'); c.restore();
  }
  // เพนกวิน d = ทิศที่กำลังไถล หรือ -1 ตอนยืน
  function penguin(c, x, y, s, d, t, lean = [0, 0]) {
    c.save(); c.translate(x + lean[0] * s * .12, y + lean[1] * s * .12);
    if (d < 0) {
      const b = Math.sin(t / 600) * s * .012;
      ell(c, 0, s * .36, s * .28, s * .09, 'rgba(30,75,110,.35)');
      ell(c, -s * .12, s * .34, s * .11, s * .055, '#f58a1f'); ell(c, s * .12, s * .34, s * .11, s * .055, '#f58a1f');
      ell(c, -s * .27, s * .08 + b, s * .075, s * .2, '#14263a', .35); ell(c, s * .27, s * .08 + b, s * .075, s * .2, '#14263a', -.35);
      ell(c, 0, -s * .02 + b, s * .27, s * .36, '#1d3550'); ell(c, 0, s * .07 + b, s * .19, s * .25, '#ffffff');
      ell(c, -s * .085, -s * .15 + b, s * .1, s * .1, '#ffffff'); ell(c, s * .085, -s * .15 + b, s * .1, s * .1, '#ffffff');
      const blink = t % 3400 < 130 ? .15 : 1;
      ell(c, -s * .075, -s * .15 + b, s * .036, s * .042 * blink, '#0c1622'); ell(c, s * .075, -s * .15 + b, s * .036, s * .042 * blink, '#0c1622');
      c.fillStyle = '#f58a1f'; c.beginPath(); c.moveTo(-s * .06, -s * .085 + b); c.lineTo(s * .06, -s * .085 + b); c.lineTo(0, -s * .01 + b); c.closePath(); c.fill();
    } else {
      c.rotate([0, Math.PI / 2, Math.PI, -Math.PI / 2][d]); // หัวชี้ไปทิศที่ไถล
      ell(c, 0, s * .04, s * .3, s * .42, 'rgba(30,75,110,.3)');
      ell(c, -s * .1, s * .38, s * .05, s * .1, '#f58a1f'); ell(c, s * .1, s * .38, s * .05, s * .1, '#f58a1f');
      ell(c, -s * .28, s * .1, s * .065, s * .2, '#14263a', .5); ell(c, s * .28, s * .1, s * .065, s * .2, '#14263a', -.5);
      ell(c, 0, s * .06, s * .24, s * .33, '#1d3550'); ell(c, 0, -s * .23, s * .175, s * .17, '#1d3550');
      c.fillStyle = '#f58a1f'; c.beginPath(); c.moveTo(-s * .06, -s * .37); c.lineTo(s * .06, -s * .37); c.lineTo(0, -s * .49); c.closePath(); c.fill();
      ell(c, -s * .1, -s * .28, s * .042, s * .042, '#ffffff'); ell(c, s * .1, -s * .28, s * .042, s * .042, '#ffffff');
      ell(c, -s * .1, -s * .29, s * .022, s * .022, '#0c1622'); ell(c, s * .1, -s * .29, s * .022, s * .022, '#0c1622');
    }
    c.restore();
  }
  function arrow(c, x1, y1, x2, y2, cell, t) {
    const a = Math.atan2(y2 - y1, x2 - x1), w = cell * .13, h = cell * .3;
    c.save(); c.globalAlpha = .75 + Math.sin(t / 220) * .2; c.strokeStyle = c.fillStyle = '#e8790a'; c.lineWidth = w; c.lineCap = 'round'; c.setLineDash([w * .1, w * 1.9]);
    c.beginPath(); c.moveTo(x1 + Math.cos(a) * cell * .55, y1 + Math.sin(a) * cell * .55); c.lineTo(x2 - Math.cos(a) * h * .9, y2 - Math.sin(a) * h * .9); c.stroke();
    c.translate(x2, y2); c.rotate(a); c.beginPath(); c.moveTo(cell * .12, 0); c.lineTo(-h * .7, -h * .7); c.lineTo(-h * .7, h * .7); c.closePath(); c.fill(); c.restore();
  }
  return { ground, fish, penguin, arrow, ell };
})();
