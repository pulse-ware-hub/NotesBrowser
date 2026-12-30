export interface Folder {
  id: string;
  name: string;
  icon: string;
  parentId: string | null;
  position: number;
  isSystem: boolean;
  createdAt: string;
}

export interface Prompt {
  id: string;
  title: string;
  content: string;
  folderId: string;
  tags: string[];
  favorite: boolean;
  pinned: boolean;
  /** Ordre manuel (tri « Manuel »). */
  position: number;
  trashedAt: string | null;
  useCount: number;
  lastUsedAt: string | null;
  createdAt: string;
  updatedAt: string;
}

/** Modifications envoyées au cœur : champs du prompt + `newVersion` (forcer une nouvelle entrée d'historique). */
export type PromptChanges = Partial<Omit<Prompt, "id">> & { newVersion?: boolean };

export interface PromptSummary {
  id: string;
  title: string;
  preview: string;
  folderId: string;
  tags: string[];
  favorite: boolean;
  pinned: boolean;
  position: number;
  trashedAt: string | null;
  updatedAt: string;
}

export interface Version {
  id: number;
  promptId: string;
  title: string;
  content: string;
  savedAt: string;
}

export interface Counts {
  all: number;
  favorites: number;
  trash: number;
  byFolder: Record<string, number>;
}

/** Sélection de la barre latérale. */
export type Selection =
  | { kind: "all" }
  | { kind: "favorites" }
  | { kind: "recent" }
  | { kind: "trash" }
  | { kind: "folder"; id: string };

export const DEFAULT_FOLDER_ID = "my-prompts";
