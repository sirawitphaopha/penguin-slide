// ปุ่มเปลี่ยนภาษา เห็นทั้งสองภาษา ภาษาที่ใช้อยู่เป็นพื้นเข้ม
import { switchLang, useLang, useWords } from "../lib/lang";
import { Ice } from "./Ice";

export function LangButton() {
  const lang = useLang();
  return (
    <Ice tone="snow" className="lang" aria-label={useWords().toOther} onClick={switchLang}>
      <span lang="th" data-on={lang === "th"}>
        ไทย
      </span>
      <span lang="en" data-on={lang === "en"}>
        EN
      </span>
    </Ice>
  );
}
