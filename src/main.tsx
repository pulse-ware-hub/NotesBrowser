import React from "react";
import ReactDOM from "react-dom/client";
import App from "./App";
import "./styles.css";

async function boot() {
  // Un fichier déposé hors de l'éditeur ne doit pas remplacer l'application.
  for (const type of ["dragover", "drop"]) {
    window.addEventListener(type, (e) => {
      if ((e as DragEvent).dataTransfer?.types.includes("Files")) e.preventDefault();
    });
  }
  // Hors application native (navigateur, `npm run dev`) : faux backend en mémoire.
  if (import.meta.env.DEV && !("__TAURI_INTERNALS__" in window)) {
    (await import("./dev-mock")).installDevMock();
  }
  ReactDOM.createRoot(document.getElementById("root") as HTMLElement).render(
    <React.StrictMode><App /></React.StrictMode>,
  );
}
void boot();
