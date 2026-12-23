// หน้าไหนเปิดอยู่ อ่านจากที่อยู่หลังเครื่องหมาย # เช่น #/play/K7QF-2M9P ส่งลิงก์ให้กันได้
import { useSyncExternalStore } from "react";

export type Page = "play" | "maps" | "lab";
export type Route = { page: Page; code: string | null };
export const PAGES: readonly Page[] = ["play", "maps", "lab"];

function read(): string {
  return location.hash;
}
function watch(tell: () => void) {
  addEventListener("hashchange", tell);
  return () => removeEventListener("hashchange", tell);
}

export function useRoute(): Route {
  const hash = useSyncExternalStore(watch, read);
  const [, page, code] = hash.split("/");
  return {
    page: PAGES.find((p) => p === page) ?? "play",
    code: code ? decodeURIComponent(code) : null,
  };
}

export function go(page: Page, code?: string) {
  location.hash = code ? `/${page}/${code}` : `/${page}`;
}

/** เปลี่ยนรหัสในที่อยู่โดยไม่เพิ่มประวัติของปุ่มย้อนกลับ */
export function markCode(page: Page, code: string) {
  history.replaceState(null, "", `#/${page}/${code}`);
}
