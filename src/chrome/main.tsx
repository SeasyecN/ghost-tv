import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "../shared/theme.css";
import { ChromeApp } from "./App";

createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <ChromeApp />
  </StrictMode>,
);
