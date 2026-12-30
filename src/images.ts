/** Images jointes : envoi au magasin, texte Markdown à insérer et adresse d'affichage. */
import { convertFileSrc } from "@tauri-apps/api/core";
import { api } from "./api";

/** `<sha256>.<extension>` — même règle que le cœur Rust. */
const SRC_RE = /(<img\b[^>]*?\s)src="attachment:([0-9a-f]{64}\.(?:png|jpg|gif|webp|svg))"/g;

export const imageFiles = (list: FileList | null | undefined): File[] =>
  [...(list ?? [])].filter((f) => f.type.startsWith("image/"));

/** Range les images et retourne le Markdown qui les affiche (une par paragraphe). */
export async function storeImages(files: File[]): Promise<string> {
  const links: string[] = [];
  for (const file of files) {
    const name = await api.addAttachment(new Uint8Array(await file.arrayBuffer()));
    const alt = file.name.replace(/\.[^.]*$/, "").replace(/[[\]\n]/g, " ").trim();
    links.push(`![${alt}](attachment:${name})`);
  }
  return links.join("\n\n");
}

const url = (name: string): string => {
  try {
    return convertFileSrc(name, "attachment");
  } catch {
    return ""; // navigateur (maquette) : pas de magasin de fichiers
  }
};

/**
 * DOMPurify retire les adresses `attachment:` : on les met de côté avant le nettoyage,
 * puis on pose l'adresse réelle, uniquement pour des noms conformes.
 */
export const protectImages = (html: string): string => html.replace(SRC_RE, '$1data-attachment="$2"');
export const resolveImages = (html: string): string =>
  html.replace(/data-attachment="([0-9a-f]{64}\.[a-z]+)"/g, (_, name: string) => `src="${url(name)}"`);
