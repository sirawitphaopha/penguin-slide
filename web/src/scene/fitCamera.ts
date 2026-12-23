// ตั้งกล้องให้เห็นกระดานเต็มที่สุดในส่วนของจอที่ไม่มีแผงบัง
import { type PerspectiveCamera, Vector3 } from "three";

/** ส่วนของจอที่ว่างให้กระดาน หน่วยจุด */
export type Free = { left: number; top: number; right: number; bottom: number };

/** มุมก้มบนจอกว้าง ราว 58 องศา เห็นทั้งหน้าเพนกวินและแนวแถว */
const TILT_WIDE = 1.02;
/** มุมก้มบนจอแนวตั้ง ราว 72 องศา กระดานเกือบเป็นจัตุรัส ช่องใหญ่ขึ้น */
const TILT_TALL = 1.26;
const looking = new Vector3();
const probe = new Vector3();

export function fitCamera(cam: PerspectiveCamera, side: number, width: number, height: number, free: Free) {
  const half = side / 2 + 0.35;
  const corners: [number, number, number][] = [];
  for (const x of [-half, half]) corners.push([x, 0, half], [x, 0, -half], [x, 0.95, -half]);
  const room = [Math.max(80, free.right - free.left), Math.max(80, free.bottom - free.top)] as const;

  const tall = Math.min(1, Math.max(0, (room[1] / room[0] - 0.8) / 0.3));
  const tilt = TILT_WIDE + (TILT_TALL - TILT_WIDE) * tall;
  looking.set(0, Math.sin(tilt), Math.cos(tilt));

  cam.aspect = width / height;
  cam.clearViewOffset();
  const measure = (dist: number) => {
    cam.position.copy(looking).multiplyScalar(dist);
    cam.lookAt(0, 0, 0);
    cam.updateMatrixWorld();
    cam.updateProjectionMatrix();
    let [x0, x1, y0, y1] = [9, -9, 9, -9];
    for (const c of corners) {
      probe.set(...c).project(cam);
      x0 = Math.min(x0, probe.x);
      x1 = Math.max(x1, probe.x);
      y0 = Math.min(y0, probe.y);
      y1 = Math.max(y1, probe.y);
    }
    return { w: ((x1 - x0) / 2) * width, h: ((y1 - y0) / 2) * height, y: (y0 + y1) / 2 };
  };
  let [near, far] = [side * 0.6, side * 12];
  for (let i = 0; i < 26; i++) {
    const mid = (near + far) / 2;
    const m = measure(mid);
    if (m.w > room[0] || m.h > room[1]) near = mid;
    else far = mid;
  }
  const m = measure(far);
  // เลื่อนภาพให้กลางกระดานไปอยู่กลางที่ว่าง
  const shiftX = width / 2 - (free.left + free.right) / 2;
  const shiftY = height / 2 - (m.y * height) / 2 - (free.top + free.bottom) / 2;
  cam.setViewOffset(width, height, shiftX, shiftY, width, height);
}
