/** Dessine les blocs ```mermaid de l'aperçu. La bibliothèque n'est chargée qu'au premier schéma. */
export async function renderDiagrams(root: HTMLElement, cancelled: () => boolean): Promise<void> {
  const blocks = [...root.querySelectorAll<HTMLElement>("pre > code.language-mermaid")];
  if (!blocks.length) return;
  const { default: mermaid } = await import("mermaid");
  const dark = window.matchMedia("(prefers-color-scheme: dark)").matches;
  // `strict` : ni script ni action au clic dans les schémas.
  mermaid.initialize({ startOnLoad: false, securityLevel: "strict", theme: dark ? "dark" : "default" });
  for (const code of blocks) {
    const id = `mmd-${crypto.randomUUID()}`;
    try {
      const { svg } = await mermaid.render(id, code.textContent ?? "");
      const pre = code.parentElement;
      if (cancelled() || !pre?.isConnected) return;
      const box = document.createElement("div");
      box.className = "mermaid-diagram";
      box.innerHTML = svg;
      pre.replaceWith(box);
    } catch {
      // Schéma en cours d'écriture ou erroné : le texte reste affiché.
      code.parentElement?.classList.add("mermaid-error");
      document.getElementById(`d${id}`)?.remove(); // image d'erreur laissée par la bibliothèque
    }
  }
}
