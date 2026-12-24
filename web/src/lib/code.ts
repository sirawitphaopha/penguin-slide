// อ่านรหัสแมพที่คนพิมพ์หรือที่มากับลิงก์ ทุกทางเข้าใช้ตัวนี้ รหัสเดียวกันจะได้เขียนแบบเดียวกันเสมอ
import { readCode, writeCode } from "../wasm/slide";

/** ข้อความที่พิมพ์ แปลงเป็นรหัสที่ถูกรูปแบบ หรือชื่อของความผิด ดูคำบนจอที่ text code.errors */
export function cleanCode(text: string): { code: string } | { why: string } {
  try {
    const [level = 0, method = 0, density = 0, seed = 0] = readCode(text);
    return { code: writeCode(level, method, density, seed) };
  } catch (e) {
    return { why: e instanceof Error ? e.message : "unreadable" };
  }
}
