import { marked } from "marked";
import DOMPurify from "dompurify";
import { protectImages, resolveImages } from "./images";

/** Markdown → HTML assaini (GitHub Flavored Markdown, retours à la ligne conservés). */
export function renderMarkdown(content: string): string {
  const html = marked.parse(content, { gfm: true, breaks: true, async: false }) as string;
  return resolveImages(DOMPurify.sanitize(protectImages(html)));
}
