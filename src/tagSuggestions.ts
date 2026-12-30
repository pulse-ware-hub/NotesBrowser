/** Tags proposés par défaut pour des notes et des cours. */
export const NOTE_TAGS = ["à revoir", "cours", "exercice", "idée", "projet", "résumé", "TP"];

const norm = (s: string) =>
  s.normalize("NFD").replace(/[̀-ͯ]/g, "").toLowerCase().trim();

const MAX = 8;

/** Tri alphabétique des tags (accents et casse ignorés). */
export const sortTags = (tags: string[]): string[] =>
  [...new Set(tags)].sort((a, b) => norm(a).localeCompare(norm(b)));

/**
 * Suggestions pour la saisie d'un tag, par ordre alphabétique. Avec une saisie : d'abord ceux qui
 * commencent par le texte, puis ceux dont un mot commence ainsi (« compose » → docker compose), puis les
 * autres correspondances. Sans saisie : les tags proposés par défaut. Tags déjà posés exclus ;
 * tags de la bibliothèque et tags par défaut confondus.
 */
export function suggestTags(
  input: string,
  library: { tag: string; count: number }[],
  current: string[],
): string[] {
  const q = norm(input.replace(/^#/, ""));
  const taken = new Set(current.map(norm));
  const seen = new Set<string>();
  const pool: string[] = [];
  const add = (name: string) => {
    const k = norm(name);
    if (!seen.has(k) && !taken.has(k)) {
      seen.add(k);
      pool.push(name);
    }
  };
  if (!q) {
    NOTE_TAGS.forEach(add);
    return pool.sort((a, b) => norm(a).localeCompare(norm(b))).slice(0, MAX);
  }
  library.forEach((t) => add(t.tag));
  NOTE_TAGS.forEach(add);
  const rank = (name: string): number | null => {
    const n = norm(name);
    if (n.startsWith(q)) return 0;
    if (n.split(/[\s\-_.]+/).some((w) => w.startsWith(q))) return 1;
    return n.includes(q) ? 2 : null;
  };
  return pool
    .map((name) => ({ name, r: rank(name) }))
    .filter((x) => x.r !== null)
    .sort((a, b) => a.r! - b.r! || norm(a.name).localeCompare(norm(b.name)))
    .slice(0, MAX)
    .map((x) => x.name);
}
