// หน้าไหนเปิดอยู่ อ่านจากที่อยู่หลังเครื่องหมาย # เช่น #/play/K7QF-2M9P ส่งลิงก์ให้กันได้
import { useSyncExternalStore } from "react";

export type Page = "play" | "maps" | "lab";
export type Route = { page: Page; code: string | null };
export const PAGES: readonly Page[] = ["play", "maps", "lab"];

function read(): string {
  return location.hash;
}
const listeners = new Set<() => void>();
function watch(tell: () => void) {
  addEventListener("hashchange", tell);
  listeners.add(tell);
  return () => {
    removeEventListener("hashchange", tell);
    listeners.delete(tell);
  };
}

/** ลิงก์ที่ถูกตัดกลางทางถอดรหัสไม่ออก ส่งตามที่เห็นไปให้ตัวอ่านรหัสบอกว่าผิด ห้ามพาเกมล้ม */
function decode(code: string): string {
  try {
    return decodeURIComponent(code);
  } catch {
    return code;
  }
}

export function useRoute(): Route {
  const hash = useSyncExternalStore(watch, read);
  const [, page, code] = hash.split("/");
  return {
    page: PAGES.find((p) => p === page) ?? "play",
    code: code ? decode(code) : null,
  };
}

export function go(page: Page, code?: string) {
  location.hash = code ? `/${page}/${code}` : `/${page}`;
}

/** เปลี่ยนรหัสในที่อยู่โดยไม่เพิ่มประวัติของปุ่มย้อนกลับ */
export function markCode(page: Page, code: string) {
  history.replaceState(null, "", `#/${page}/${code}`);
  // แก้ที่อยู่แบบนี้เบราว์เซอร์ไม่ส่งข่าว ไม่บอกเองแล้วเกมนึกว่ามีคนเปิดลิงก์แมพเก่า สลับสองแมพไปมาไม่จบ
  for (const tell of listeners) tell();
}
