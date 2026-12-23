"""รวมทุกไฟล์ใน src เป็น index.html ไฟล์เดียว ฝังฟอนต์ไว้ข้างใน เปิดได้โดยไม่ต้องมีเน็ต"""
import base64, pathlib
here = pathlib.Path(__file__).parent; src = here / "src"
read = lambda n: (src / n).read_text("utf-8")
def face(name, file, weight, extra=""):
    data = base64.b64encode((src / "fonts" / file).read_bytes()).decode()
    return f'@font-face{{font-family:"{name}";font-weight:{weight};src:url(data:font/woff2;base64,{data}) format("woff2");{extra}}}'
fonts = "\n".join([face("IceSpace", "space-400.woff2", 400), face("IceSpace", "space-600.woff2", 600), face("IceMono", "mono.woff2", "400 700", "unicode-range:U+21-7E,U+B7"), face("IceThai", "thai-400.woff2", 400), face("IceThai", "thai-600.woff2", 600)])
page = read("page.html").replace("/*FONTS*/", fonts).replace("/*STYLE*/", read("style.css"))
page = page.replace("/*SCRIPT*/", "\n".join(read(n) for n in ("engine.js", "draw.js", "game.js")))
(here / "index.html").write_text(page, "utf-8", newline="\n")
print("index.html", round((here / "index.html").stat().st_size / 1024), "KB")
