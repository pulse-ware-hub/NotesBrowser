//! Import d'un dossier de fichiers Markdown : chaque sous-dossier devient un dossier, chaque `.md` une note.
//! L'en-tête écrit par l'export Markdown (titre, tags, favori, épingle, dates) est relu s'il est présent.

use std::path::Path;

use rusqlite::{params, Connection, OptionalExtension};

use crate::attachments;
use crate::models::{ImportReport, DEFAULT_FOLDER_ID, DEFAULT_FOLDER_NAME};
use crate::store;

type Result<T> = std::result::Result<T, String>;

/// Noms du dossier par défaut dans un export (Notes Browser ou Tips Commands).
const DEFAULT_NAMES: [&str; 2] = [DEFAULT_FOLDER_NAME, "Mes commandes"];

#[derive(Default)]
struct Note {
    title: String,
    content: String,
    tags: Vec<String>,
    favorite: bool,
    pinned: bool,
    created: Option<String>,
    updated: Option<String>,
}

fn parse(raw: &str, stem: &str) -> Note {
    let text = raw.trim_start_matches('\u{feff}').replace("\r\n", "\n");
    let header = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .filter(|(head, _)| head.lines().any(|l| l.starts_with("title: ")));
    let Some((head, body)) = header else {
        // Fichier Markdown ordinaire : tout est conservé, le nom du fichier sert de titre.
        return Note { title: stem.to_string(), content: text, ..Default::default() };
    };
    let body = body.strip_prefix('\n').unwrap_or(body);
    let mut note = Note { content: body.strip_suffix('\n').unwrap_or(body).to_string(), ..Default::default() };
    for (key, value) in head.lines().filter_map(|l| l.split_once(": ")) {
        match key {
            "title" => note.title = serde_json::from_str(value).unwrap_or_else(|_| value.to_string()),
            "tags" => note.tags = serde_json::from_str(value).unwrap_or_default(),
            "favorite" => note.favorite = value == "true",
            "pinned" => note.pinned = value == "true",
            "created" => note.created = serde_json::from_str(value).ok(),
            "updated" => note.updated = serde_json::from_str(value).ok(),
            _ => {}
        }
    }
    note
}

fn is_markdown(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("md") || e.eq_ignore_ascii_case("markdown"))
}

/// Sous-dossiers et fichiers Markdown de `dir`, triés ; éléments cachés et liens symboliques ignorés.
fn entries(dir: &Path) -> Result<(Vec<std::path::PathBuf>, Vec<std::path::PathBuf>)> {
    let read = |e: std::io::Error| format!("E_READ_FAILED:{e}");
    let (mut dirs, mut files) = (Vec::new(), Vec::new());
    for entry in std::fs::read_dir(dir).map_err(read)? {
        let entry = entry.map_err(read)?;
        if entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        let kind = entry.file_type().map_err(read)?;
        if kind.is_dir() {
            dirs.push(entry.path());
        } else if kind.is_file() && is_markdown(&entry.path()) {
            files.push(entry.path());
        }
    }
    dirs.sort();
    files.sort();
    Ok((dirs, files))
}

/// Vrai si l'arborescence contient au moins un fichier Markdown (pas de dossiers vides créés).
fn has_notes(dir: &Path) -> Result<bool> {
    let (dirs, files) = entries(dir)?;
    if !files.is_empty() {
        return Ok(true);
    }
    for d in dirs {
        if has_notes(&d)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn name_of(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().trim().to_string()).unwrap_or_default()
}

/// Dossier de ce nom sous `parent`, créé au besoin (un nouvel import complète les dossiers existants).
fn folder_for(conn: &Connection, name: &str, parent: Option<&str>, report: &mut ImportReport) -> Result<String> {
    if parent.is_none() && DEFAULT_NAMES.contains(&name) {
        return Ok(DEFAULT_FOLDER_ID.to_string());
    }
    let found: Option<String> = conn
        .query_row(
            "SELECT id FROM folders WHERE parent_id IS ?1 AND name = ?2",
            params![parent, name],
            |r| r.get(0),
        )
        .optional()
        .map_err(|e| e.to_string())?;
    if let Some(id) = found {
        return Ok(id);
    }
    report.folders += 1;
    Ok(store::create_folder(conn, name, parent)?.id)
}

/// Où ranger les images, et dossier choisi (rien n'est lu en dehors).
struct Images<'a> {
    store: &'a Path,
    root: &'a Path,
}

/// `%20` → espace, etc.
fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (Vec::with_capacity(b.len()), 0);
    while i < b.len() {
        let hex = (b[i] == b'%').then(|| s.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten();
        match hex {
            Some(v) => {
                out.push(v);
                i += 3;
            }
            None => {
                out.push(b[i]);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Cibles d'images d'une ligne : `![…](cible)` et `<img src="cible">`.
fn image_targets(line: &str) -> Vec<String> {
    let mut found = Vec::new();
    for part in line.split("![").skip(1) {
        let Some(open) = part.find("](") else { continue };
        let rest = &part[open + 2..];
        let target = if let Some(r) = rest.strip_prefix('<') {
            r.find('>').map(|e| &r[..e])
        } else {
            let mut depth = 0;
            rest.char_indices()
                .find(|&(_, c)| {
                    depth += i32::from(c == '(') - i32::from(c == ')');
                    depth < 0
                })
                .map(|(e, _)| rest[..e].split(" \"").next().unwrap_or("").trim())
        };
        found.extend(target.map(str::to_string));
    }
    for part in line.split("<img ").skip(1) {
        let tag = &part[..part.find('>').unwrap_or(part.len())];
        if let Some(src) = tag.split("src=\"").nth(1).and_then(|s| s.split('"').next()) {
            found.push(src.to_string());
        }
    }
    found
}

/// Copie dans le magasin les images locales liées par une note et réécrit leurs liens.
fn adopt_images(content: &str, note_dir: &Path, images: &Images, missing: &mut usize) -> Result<String> {
    let root = images.root.canonicalize().map_err(|e| format!("E_READ_FAILED:{e}"))?;
    let mut fenced = false;
    let mut lines = Vec::new();
    for line in content.split('\n') {
        let mut line = line.to_string();
        if line.trim_start().starts_with("```") || line.trim_start().starts_with("~~~") {
            fenced = !fenced;
        } else if !fenced {
            for target in image_targets(&line) {
                // Liens web, `data:` et pièces jointes déjà rangées : inchangés.
                if target.is_empty() || target.contains(':') {
                    continue;
                }
                let path = note_dir.join(percent_decode(&target));
                let name = path
                    .canonicalize()
                    .ok()
                    .filter(|p| p.starts_with(&root))
                    .and_then(|p| std::fs::metadata(&p).ok().filter(|m| m.len() <= attachments::MAX_BYTES as u64).map(|_| p))
                    .and_then(|p| std::fs::read(p).ok())
                    .and_then(|bytes| attachments::save(images.store, &bytes).ok());
                match name {
                    Some(name) => {
                        let new = format!("attachment:{name}");
                        line = line
                            .replace(&format!("](<{target}>"), &format!("]({new}"))
                            .replace(&format!("]({target}"), &format!("]({new}"))
                            .replace(&format!("src=\"{target}\""), &format!("src=\"{new}\""));
                    }
                    None => *missing += 1,
                }
            }
        }
        lines.push(line);
    }
    Ok(lines.join("\n"))
}

fn add_note(conn: &Connection, folder: &str, file: &Path, images: &Images, report: &mut ImportReport) -> Result<()> {
    let db = |e: rusqlite::Error| e.to_string();
    let raw = std::fs::read_to_string(file)
        .map_err(|e| format!("E_READ_FAILED:{} ({e})", file.display()))?;
    let stem = file.file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or_default();
    let mut note = parse(&raw, &stem);
    let note_dir = file.parent().unwrap_or(images.root);
    note.content = adopt_images(&note.content, note_dir, images, &mut report.missing_images)?;
    // Déjà présente (même dossier, titre et texte) : un second import ne crée pas de doublon.
    let exists: bool = conn
        .query_row(
            "SELECT EXISTS (SELECT 1 FROM prompts WHERE folder_id = ?1 AND title = ?2 AND content = ?3)",
            params![folder, note.title, note.content],
            |r| r.get(0),
        )
        .map_err(db)?;
    if exists {
        return Ok(());
    }
    let id = store::create_prompt(conn, Some(folder), None)?.id;
    conn.execute(
        "UPDATE prompts SET title = ?1, content = ?2, tags = ?3, favorite = ?4, pinned = ?5,
                created_at = COALESCE(?6, created_at), updated_at = COALESCE(?7, updated_at) WHERE id = ?8",
        params![
            note.title,
            note.content,
            serde_json::to_string(&note.tags).map_err(|e| e.to_string())?,
            note.favorite as i64,
            note.pinned as i64,
            note.created,
            note.updated,
            id
        ],
    )
    .map_err(db)?;
    report.prompts += 1;
    Ok(())
}

fn walk(conn: &Connection, dir: &Path, folder: &str, images: &Images, report: &mut ImportReport) -> Result<()> {
    let (dirs, files) = entries(dir)?;
    for file in files {
        add_note(conn, folder, &file, images, report)?;
    }
    for d in dirs {
        if has_notes(&d)? {
            let id = folder_for(conn, &name_of(&d), Some(folder), report)?;
            walk(conn, &d, &id, images, report)?;
        }
    }
    Ok(())
}

/// Dossier choisi avec des `.md` à sa racine : il devient un dossier. Sinon (dossier d'export),
/// ses sous-dossiers sont placés à la racine. Tout ou rien : une erreur annule l'import.
pub fn import_markdown_tree(conn: &Connection, dir: &Path, store_dir: &Path) -> Result<ImportReport> {
    let images = Images { store: store_dir, root: dir };
    let tx = conn.unchecked_transaction().map_err(|e| e.to_string())?;
    let mut report = ImportReport { folders: 0, prompts: 0, missing_images: 0 };
    let (dirs, files) = entries(dir)?;
    let roots = if files.is_empty() { dirs } else { vec![dir.to_path_buf()] };
    for d in roots {
        if has_notes(&d)? {
            let id = folder_for(&tx, &name_of(&d), None, &mut report)?;
            walk(&tx, &d, &id, &images, &mut report)?;
        }
    }
    tx.commit().map_err(|e| e.to_string())?;
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::ExportScope;

    fn db() -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        store::init(&conn).unwrap();
        conn
    }

    fn temp() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("nb-import-{}", uuid::Uuid::new_v4()))
    }

    #[test]
    fn an_export_is_imported_back_with_its_folders_and_is_not_duplicated() {
        let src = db();
        let sprint = store::create_folder(&src, "Sprint 1", None).unwrap();
        let sub = store::create_folder(&src, "Docker", Some(&sprint.id)).unwrap();
        let p = store::create_prompt(&src, Some(&sub.id), None).unwrap();
        src.execute(
            "UPDATE prompts SET title = 'Volumes : \"bases\"', content = ?1, tags = '[\"cours\"]', pinned = 1 WHERE id = ?2",
            params!["# Titre\n\n---\n\nfin", p.id],
        )
        .unwrap();
        let dir = temp();
        store::export_markdown_tree(&src, &dir, &ExportScope { kind: "all".into(), id: None }, &dir).unwrap();

        let dst = db();
        let r = import_markdown_tree(&dst, &dir, &dir.join(".store")).unwrap();
        assert_eq!((r.folders, r.prompts), (2, 1));
        let (title, content, tags, pinned, parent): (String, String, String, i64, String) = dst
            .query_row(
                "SELECT p.title, p.content, p.tags, p.pinned, up.name FROM prompts p
                 JOIN folders f ON f.id = p.folder_id JOIN folders up ON up.id = f.parent_id",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )
            .unwrap();
        assert_eq!(title, "Volumes : \"bases\"");
        assert_eq!(content, "# Titre\n\n---\n\nfin");
        assert_eq!((tags.as_str(), pinned, parent.as_str()), ("[\"cours\"]", 1, "Sprint 1"));
        let again = import_markdown_tree(&dst, &dir, &dir.join(".store")).unwrap();
        assert_eq!((again.folders, again.prompts), (0, 0));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn a_plain_folder_keeps_its_name_and_the_old_default_folder_is_merged() {
        let dir = temp();
        let course = dir.join("RAGOps");
        std::fs::create_dir_all(course.join("vide")).unwrap();
        std::fs::write(course.join("1_Intro.md"), "---\nun séparateur\n---\ntexte").unwrap();
        std::fs::write(course.join("image.png"), "x").unwrap();
        let conn = db();
        let r = import_markdown_tree(&conn, &course, &dir.join(".store")).unwrap();
        assert_eq!((r.folders, r.prompts), (1, 1));
        let content: String = conn.query_row("SELECT content FROM prompts", [], |r| r.get(0)).unwrap();
        assert_eq!(content, "---\nun séparateur\n---\ntexte");

        let export = dir.join("export");
        std::fs::create_dir_all(export.join("Mes commandes")).unwrap();
        std::fs::write(export.join("Mes commandes").join("a.md"), "a").unwrap();
        let r = import_markdown_tree(&conn, &export, &dir.join(".store")).unwrap();
        assert_eq!((r.folders, r.prompts), (0, 1));
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn linked_local_images_are_copied_but_nothing_outside_the_folder() {
        let dir = temp();
        let course = dir.join("Cours A");
        std::fs::create_dir_all(course.join("img dir")).unwrap();
        std::fs::write(course.join("img dir").join("a (1).png"), b"\x89PNG\r\n\x1a\nA").unwrap();
        std::fs::write(dir.join("secret.png"), b"\x89PNG\r\n\x1a\nS").unwrap();
        std::fs::write(
            course.join("n.md"),
            "![a](img%20dir/a%20(1).png) ![w](https://x.test/y.png)\n![s](../secret.png)\n```\n![c](img%20dir/a%20(1).png)\n```",
        )
        .unwrap();
        let conn = db();
        let store_dir = dir.join(".store");
        let r = import_markdown_tree(&conn, &course, &store_dir).unwrap();
        assert_eq!((r.prompts, r.missing_images), (1, 1));
        let content: String = conn.query_row("SELECT content FROM prompts", [], |r| r.get(0)).unwrap();
        assert!(content.starts_with("![a](attachment:"));
        assert!(content.contains("![s](../secret.png)") && content.contains("```\n![c](img%20dir"));
        assert_eq!(std::fs::read_dir(&store_dir).unwrap().count(), 1);
        std::fs::remove_dir_all(&dir).ok();
    }
}
