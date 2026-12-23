import "@fontsource/pattaya/thai-400.css";
import "@fontsource/pattaya/latin-400.css";
import "@fontsource/sarabun/latin-400.css";
import "@fontsource/sarabun/latin-600.css";
import "@fontsource/sarabun/latin-700.css";
import "@fontsource/sarabun/latin-800.css";
import "@fontsource/sarabun/thai-400.css";
import "@fontsource/sarabun/thai-600.css";
import "@fontsource/sarabun/thai-700.css";
import "@fontsource/sarabun/thai-800.css";
import "@fontsource-variable/roboto-mono/wght.css";
import { createRoot } from "react-dom/client";
import { App } from "./App";
import { startSound } from "./lib/sound";
import "./styles/main.css";
import { Safety } from "./ui/Safety";

startSound();
const root = document.getElementById("root");
if (root)
  createRoot(root).render(
    <Safety>
      <App />
    </Safety>,
  );
