// ภาษาที่ใช้อยู่ จำไว้ในเครื่อง · ครั้งแรกดูจากเครื่องคนเล่น
import { useSyncExternalStore } from "react";
import { en } from "../text/en";
import { th, type Words } from "../text/th";

export type Lang = "th" | "en";
const KEY = "penguin-slide-lang";
const TEXT: Record<Lang, Words> = { th, en };

function first(): Lang {
  try {
    const kept = localStorage.getItem(KEY);
    if (kept === "th" || kept === "en") return kept;
  } catch {
    // เบราว์เซอร์ไม่ให้อ่าน ดูจากเครื่องแทน
  }
  // คนไทยหลายคนตั้งเครื่องเป็นอังกฤษ จึงดูเขตเวลาด้วย
  const thai = navigator.languages.some((l) => l.toLowerCase().startsWith("th"));
  return thai || Intl.DateTimeFormat().resolvedOptions().timeZone === "Asia/Bangkok" ? "th" : "en";
}

let lang = first();
const listeners = new Set<() => void>();
/** ตัวอ่านหน้าจอกับแท็บของเบราว์เซอร์ต้องรู้ภาษาด้วย */
function dress() {
  document.documentElement.lang = lang;
  document.title = TEXT[lang].name.join("");
}
dress();

export function switchLang() {
  lang = lang === "th" ? "en" : "th";
  try {
    localStorage.setItem(KEY, lang);
  } catch {
    // จำไม่ได้ แต่ยังเปลี่ยนภาษาได้
  }
  dress();
  for (const tell of listeners) tell();
}

export function useLang(): Lang {
  return useSyncExternalStore(
    (tell) => {
      listeners.add(tell);
      return () => listeners.delete(tell);
    },
    () => lang,
  );
}
/** คำบนจอของภาษาที่ใช้อยู่ เปลี่ยนภาษาแล้ววาดใหม่เอง */
export const useWords = (): Words => TEXT[useLang()];
/** ใช้นอกชิ้นส่วนหน้าจอ */
export const words = (): Words => TEXT[lang];
