//! Pièces jointes (images) : un seul magasin pour toute l'application, indépendant des dossiers.
//! Chaque fichier est nommé d'après son contenu (SHA-256), donc sans doublon. Les notes y font
//! référence par `attachment:<nom>`.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rusqlite::Connection;
use sha2::{Digest, Sha256};
use tauri::http::{Request, Response};

use crate::models::{Backup, ImportReport};
use crate::store;

type Result<T> = std::result::Result<T, String>;

/// Dossier du magasin, partagé avec les commandes et le protocole d'affichage.
pub struct Attachments(pub PathBuf);

pub const SCHEME: &str = "attachment";
const PREFIX: &str = "attachment:";
pub const MAX_BYTES: usize = 20 * 1024 * 1024;
const EXTENSIONS: [&str; 5] = ["png", "jpg", "gif", "webp", "svg"];
/// Une image non référencée n'est supprimée qu'après ce délai.
const ORPHAN_AGE: Duration = Duration::from_secs(24 * 3600);

/// Format reconnu d'après le contenu (jamais d'après le nom).
fn sniff(bytes: &[u8]) -> Option<&'static str> {
    if bytes.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("png")
    } else if bytes.starts_with(&[0xff, 0xd8, 0xff]) {
        Some("jpg")
    } else if bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a") {
        Some("gif")
    } else if bytes.len() > 12 && &bytes[..4] == b"RIFF" && &bytes[8..12] == b"WEBP" {
        Some("webp")
    } else {
        let head = String::from_utf8_lossy(&bytes[..bytes.len().min(1024)]);
        let head = head.trim_start_matches('\u{feff}').trim_start();
        (head.starts_with("<svg") || (head.starts_with("<?xml") && head.contains("<svg"))).then_some("svg")
    }
}

/// `<64 hexadécimaux>.<extension connue>` : rien d'autre n'atteint le disque (pas de `../`).
pub fn is_valid_name(name: &str) -> bool {
    name.split_once('.').is_some_and(|(hash, ext)| {
        hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)) && EXTENSIONS.contains(&ext)
    })
}

fn name_for(bytes: &[u8]) -> Result<String> {
    if bytes.len() > MAX_BYTES {
        return Err("E_IMAGE_TOO_LARGE".into());
    }
    let ext = sniff(bytes).ok_or("E_IMAGE_FORMAT")?;
    let hash: String = Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{hash}.{ext}"))
}

/// Range une image et retourne son nom.
pub fn save(dir: &Path, bytes: &[u8]) -> Result<String> {
    let name = name_for(bytes)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("E_MKDIR_FAILED:{e}"))?;
    let path = dir.join(&name);
    if !path.exists() {
        std::fs::write(&path, bytes).map_err(|e| format!("E_WRITE_FAILED:{e}"))?;
    }
    Ok(name)
}

/// Noms référencés dans un texte.
pub fn references(content: &str) -> Vec<String> {
    content
        .split(PREFIX)
        .skip(1)
        .filter_map(|rest| {
            let dot = rest.find('.')?;
            EXTENSIONS.iter().find_map(|ext| {
                let name = rest.get(..dot + 1 + ext.len())?;
                (name.ends_with(ext) && is_valid_name(name)).then(|| name.to_string())
            })
        })
        .collect()
}

/// Retire les images d'un extrait de liste (le lien n'apporte rien à la lecture).
pub fn strip_images(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("![") {
        out.push_str(&rest[..start]);
        let tail = &rest[start..];
        match tail.find("](attachment:") {
            Some(mid) if !tail[2..mid].contains("![") => match tail[mid..].find(')') {
                Some(end) => rest = &tail[mid + end + 1..],
                None => return out, // lien coupé par la fin de l'extrait
            },
            _ => {
                out.push_str("![");
                rest = &tail[2..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// Pour un export Markdown : copie les images dans `<dir>/_images` et rend les liens relatifs.
pub fn localize(content: &str, store_dir: &Path, note_dir: &Path) -> Result<String> {
    let mut out = content.to_string();
    for name in references(content) {
        let source = store_dir.join(&name);
        if !source.is_file() {
            continue;
        }
        let images = note_dir.join("_images");
        std::fs::create_dir_all(&images).map_err(|e| format!("E_MKDIR_FAILED:{e}"))?;
        std::fs::copy(&source, images.join(&name)).map_err(|e| format!("E_WRITE_FAILED:{e}"))?;
        out = out.replace(&format!("{PREFIX}{name}"), &format!("_images/{name}"));
    }
    Ok(out)
}

// ── Sauvegarde (.zip : library.json + attachments/) ──────────────────────────

pub fn write_backup(path: &Path, backup: &Backup, store_dir: &Path) -> Result<()> {
    let fail = |e: &dyn std::fmt::Display| format!("E_WRITE_FAILED:{e}");
    let json = serde_json::to_vec_pretty(backup).map_err(|e| fail(&e))?;
    let names: std::collections::BTreeSet<String> =
        backup.prompts.iter().flat_map(|p| references(&p.content)).collect();
    // Écriture à côté puis renommage : une erreur n'abîme pas une sauvegarde existante.
    let partial = path.with_extension("zip.partial");
    let mut zip = zip::ZipWriter::new(std::fs::File::create(&partial).map_err(|e| fail(&e))?);
    let options = zip::write::SimpleFileOptions::default();
    zip.start_file("library.json", options).map_err(|e| fail(&e))?;
    zip.write_all(&json).map_err(|e| fail(&e))?;
    for name in names {
        let Ok(bytes) = std::fs::read(store_dir.join(&name)) else { continue };
        zip.start_file(format!("attachments/{name}"), options).map_err(|e| fail(&e))?;
        zip.write_all(&bytes).map_err(|e| fail(&e))?;
    }
    zip.finish().map_err(|e| fail(&e))?;
    std::fs::rename(&partial, path).map_err(|e| fail(&e))
}

/// Importe une sauvegarde `.zip`, ou un ancien `.json` (sans images).
pub fn read_backup(conn: &Connection, path: &Path, store_dir: &Path) -> Result<ImportReport> {
    let invalid = |e: &dyn std::fmt::Display| format!("E_BACKUP_INVALID:{e}");
    let bytes = std::fs::read(path).map_err(|e| format!("E_READ_FAILED:{e}"))?;
    if !bytes.starts_with(b"PK") {
        let backup: Backup = serde_json::from_slice(&bytes).map_err(|e| invalid(&e))?;
        return store::import_backup(conn, &backup);
    }
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes)).map_err(|e| invalid(&e))?;
    let backup: Backup = {
        let file = zip.by_name("library.json").map_err(|e| invalid(&e))?;
        serde_json::from_reader(file).map_err(|e| invalid(&e))?
    };
    for i in 0..zip.len() {
        let file = zip.by_index(i).map_err(|e| invalid(&e))?;
        let Some(name) = file.name().strip_prefix("attachments/").map(str::to_string) else { continue };
        if !is_valid_name(&name) {
            continue;
        }
        let mut data = Vec::new();
        file.take(MAX_BYTES as u64 + 1).read_to_end(&mut data).map_err(|e| invalid(&e))?;
        // Le contenu doit correspondre au nom annoncé.
        if name_for(&data).is_ok_and(|real| real == name) {
            save(store_dir, &data)?;
        }
    }
    store::import_backup(conn, &backup)
}

// ── Nettoyage et affichage ───────────────────────────────────────────────────

/// Supprime les images qu'aucune note (corbeille comprise) ni aucune version n'utilise.
pub fn purge_orphans(conn: &Connection, dir: &Path, min_age: Option<Duration>) -> Result<usize> {
    let err = |e: rusqlite::Error| e.to_string();
    let Ok(files) = std::fs::read_dir(dir) else { return Ok(0) };
    let mut stmt = conn
        .prepare(
            "SELECT content FROM prompts WHERE instr(content, 'attachment:') > 0
             UNION ALL SELECT content FROM prompt_versions WHERE instr(content, 'attachment:') > 0",
        )
        .map_err(err)?;
    let mut used = std::collections::HashSet::new();
    for content in stmt.query_map([], |r| r.get::<_, String>(0)).map_err(err)? {
        used.extend(references(&content.map_err(err)?));
    }
    let min_age = min_age.unwrap_or(ORPHAN_AGE);
    let mut removed = 0;
    for file in files.flatten() {
        let name = file.file_name().to_string_lossy().to_string();
        let age = file
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| SystemTime::now().duration_since(t).ok())
            .unwrap_or_default();
        if is_valid_name(&name) && !used.contains(&name) && age >= min_age && std::fs::remove_file(file.path()).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}

/// Réponse du protocole `attachment://localhost/<nom>` utilisé par l'aperçu.
pub fn serve(dir: &Path, request: &Request<Vec<u8>>) -> Response<Vec<u8>> {
    let name = request.uri().path().trim_start_matches('/');
    let bytes = is_valid_name(name).then(|| std::fs::read(dir.join(name)).ok()).flatten();
    let response = match bytes {
        Some(bytes) => {
            let mime = match name.rsplit('.').next() {
                Some("png") => "image/png",
                Some("jpg") => "image/jpeg",
                Some("gif") => "image/gif",
                Some("webp") => "image/webp",
                _ => "image/svg+xml",
            };
            Response::builder()
                .header("Content-Type", mime)
                // Un SVG ne doit jamais exécuter de script.
                .header("Content-Security-Policy", "default-src 'none'; style-src 'unsafe-inline'; sandbox")
                .header("X-Content-Type-Options", "nosniff")
                .body(bytes)
        }
        None => Response::builder().status(404).body(Vec::new()),
    };
    response.expect("réponse HTTP valide")
}

#[cfg(test)]
mod tests {
    use super::*;

    const PNG: &[u8] = b"\x89PNG\r\n\x1a\nfaux contenu";

    fn temp() -> PathBuf {
        std::env::temp_dir().join(format!("nb-att-{}", uuid::Uuid::new_v4()))
    }

    fn db_with(content: &str) -> Connection {
        let conn = Connection::open_in_memory().unwrap();
        store::init(&conn).unwrap();
        let p = store::create_prompt(&conn, None, None).unwrap();
        conn.execute("UPDATE prompts SET content = ?1 WHERE id = ?2", [content, &p.id]).unwrap();
        conn
    }

    #[test]
    fn only_images_are_stored_once_and_names_are_strict() {
        let dir = temp();
        let name = save(&dir, PNG).unwrap();
        assert_eq!(save(&dir, PNG).unwrap(), name);
        assert!(is_valid_name(&name) && name.ends_with(".png"));
        assert_eq!(save(&dir, b"texte").unwrap_err(), "E_IMAGE_FORMAT");
        assert!(!is_valid_name("../x.png") && !is_valid_name("abc.png"));
        let text = format!("a ![é](attachment:{name}) b attachment:../../etc.png");
        assert_eq!(references(&text), vec![name.clone()]);
        assert_eq!(strip_images(&text), "a  b attachment:../../etc.png");
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn export_backup_and_cleanup_follow_the_references() {
        let dir = temp();
        let store_dir = dir.join("store");
        let used = save(&store_dir, PNG).unwrap();
        let orphan = save(&store_dir, b"GIF89a inutile").unwrap();
        let conn = db_with(&format!("![x](attachment:{used})"));

        let out = localize(&format!("![x](attachment:{used})"), &store_dir, &dir.join("md")).unwrap();
        assert_eq!(out, format!("![x](_images/{used})"));
        assert!(dir.join("md/_images").join(&used).is_file());

        let zip = dir.join("s.zip");
        write_backup(&zip, &store::export_backup(&conn).unwrap(), &store_dir).unwrap();
        let other = dir.join("other");
        let empty = Connection::open_in_memory().unwrap();
        store::init(&empty).unwrap();
        assert_eq!(read_backup(&empty, &zip, &other).unwrap().prompts, 1);
        assert!(other.join(&used).is_file() && !other.join(&orphan).exists());

        assert_eq!(purge_orphans(&conn, &store_dir, None).unwrap(), 0); // trop récente
        assert_eq!(purge_orphans(&conn, &store_dir, Some(Duration::ZERO)).unwrap(), 1);
        assert!(store_dir.join(&used).is_file() && !store_dir.join(&orphan).exists());
        std::fs::remove_dir_all(&dir).ok();
    }
}
