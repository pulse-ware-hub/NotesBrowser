# Emmanuel ROMAIN - 2026
# Pulse-ware
# Notes Browser

🇬🇧 [Read in English](README.md)

Gestionnaire de notes et de cours en Markdown pour macOS, dans l'esprit d'Apple Notes : une arborescence de dossiers, une liste, un éditeur.
Application native légère (Tauri 2 : cœur Rust + interface React), données stockées **localement** dans SQLite.

<p align="center"><img src="docs/screenshot.fr.png" alt="Fenêtre principale de Notes Browser" width="820"></p>

## Fonctionnalités

- **Dossiers** imbriqués : « Mes notes » (dossier par défaut, non supprimable), plus **Cours** et **Projets**, créés au
  premier lancement. Renommez, supprimez ou ajoutez des dossiers et sous-dossiers.
- **Markdown** avec barre de mise en forme et bascule **Édition / Aperçu** (`⇧⌘P`). **Copier** prend toute la note ;
  chaque bloc de code de l'aperçu a son propre bouton Copier.
- **Images** : collez une capture (`⌘V`), glissez un fichier ou utilisez le bouton image (PNG, JPEG, GIF, WebP, SVG,
  20 Mo maximum). Elles sont rangées dans un magasin unique, sans doublons : déplacer une note ne casse aucun lien.
- **Schémas** : les blocs ```` ```mermaid ```` sont dessinés dans l'aperçu.
- **Blocs de code** : Bash, Python, JavaScript, YAML, JSON, SQL ou Mermaid (`⌥⌘1…7`).
- **Tri** alphabétique par défaut (casse et accents ignorés, 2 avant 10). Le bouton ⇅ propose Z → A, date de
  modification (liste) ou ordre **manuel** par glisser-déposer. L'ordre est mémorisé.
- **Colonnes** redimensionnables (glissez leur bord, double-clic pour la largeur par défaut) et repliables.
- **Tags** avec complétion, favoris, notes épinglées, corbeille (30 jours), historique des versions.
- **Recherche** instantanée (titre, contenu, tags ; accents ignorés). Un clic sur un résultat va à la première occurrence.
- **Mise en forme par IA** (Claude ou Gemini) : titres, listes, tableaux, blocs de code, sans changer le contenu.
- **Import et export** : dossier Markdown avec ses sous-dossiers et ses images, CSV, sauvegarde complète `.zip`.
- Interface en **français** et en **anglais**, thème clair ou sombre automatique.

## Prérequis

| Outil | Version testée | Installation |
|---|---|---|
| macOS | 26 (Apple Silicon) | — |
| Outils en ligne de commande Xcode | — | `xcode-select --install` (Xcode complet **non** requis) |
| Node.js + npm | 24 / 11 | <https://nodejs.org> |
| Rust (via rustup) | 1.97 | <https://rustup.rs> |

## Lancement

```bash
cd NotesBrowser
npm install
npm run tauri dev
```

La première compilation Rust prend quelques minutes ; les suivantes sont rapides. 
Le frontend se recharge à chaud et le cœur Rust se recompile automatiquement à chaque modification.

| Commande | Rôle |
|---|---|
| `npm run tauri dev` | Application native (SQLite réel, Trousseau) |
| `npm run dev` | Interface seule dans un navigateur, avec un **faux backend en mémoire** (`src/dev-mock.ts`) — pratique pour tester l'UI, sans persistance |
| `npm run build` | Vérification TypeScript + build du frontend |
| `cd src-tauri && cargo test --lib` | Tests du cœur Rust |
| `npm run tauri build -- --bundles app` | Produit `Notes Browser.app` (~7 Mo) dans `src-tauri/target/release/bundle/macos/` |

L'application produite n'est **pas signée** : au premier lancement, faites clic droit ▸ **Ouvrir** (Gatekeeper).

## Utilisation

### Raccourcis clavier

| Raccourci | Action |
|---|---|
| `⌘N` / `⇧⌘N` | Nouvelle note / nouveau dossier |
| `⌘F` | Rechercher |
| `⌥⌘S` / `⌥⌘L` | Replier la barre latérale / la liste des notes |
| `⌘B` / `⌘I` / `⇧⌘X` | Gras / italique / barré |
| `⇧⌘H` | Titre |
| `⌘E` / `⌥⌘C` | Code en ligne / bloc de code |
| `⇧⌘8` / `⇧⌘7` / `⇧⌘L` | Liste à puces / numérotée / cases à cocher |
| `⇧⌘9` / `⌘K` | Citation / lien |
| `⌥↑` / `⌥↓` | Déplacer la ligne |
| `⇧⌘D` / `⌘/` | Dupliquer / commenter la ligne |

Le bouton ⌨ de la barre de mise en forme les liste. Fermer la fenêtre (ou `⌘Q`) quitte l'application.

### Import, export et sauvegarde

Tout est dans le menu **Sauvegarde**, en bas de la barre latérale.

- **Importer un dossier Markdown** : reprend les sous-dossiers et copie les images locales situées dans le dossier
  choisi. La syntaxe Obsidian `![[image.png]]` n'est pas reconnue.
- **Exporter tout en Markdown** : les images sont recopiées dans des sous-dossiers `_images`.
- **Sauvegarde complète** : un `.zip` avec la bibliothèque et les images. Les sauvegardes `.json` s'importent aussi.

Les liens d'images d'une note copiée avec **Copier** ne fonctionnent que dans Notes Browser.

### Mise en forme par IA

1. Ouvrez les **Réglages** (roue dentée en bas de la barre latérale).
2. Choisissez **Claude** ou **Gemini**, collez votre clé API, puis **Tester la connexion**.
3. Dans l'éditeur, cliquez sur **Mettre en forme**.

Les clés sont stockées dans le **Trousseau macOS**. Le texte de la note est envoyé au fournisseur choisi ; les images
elles-mêmes ne le sont pas. Clés : <https://console.anthropic.com> · <https://aistudio.google.com/apikey>.

### Données

Dans `~/Library/Application Support/com.pulseware.notesbrowser/` : la base `notesbrowser.db` et le dossier
`attachments/` (images). Une image qu'aucune note ni version n'utilise est supprimée au démarrage, après 24 h.

## Structure du projet

```
NotesBrowser/
├── src/                  Interface React + TypeScript
│   ├── assets/           Icône et logo Pulse-Ware
│   ├── components/       Sidebar, PromptList, Editor, AiPanel…
│   ├── i18n/             Dictionnaires fr.ts / en.ts
│   ├── images.ts         Images jointes
│   ├── mermaid.ts        Schémas
│   ├── dev-mock.ts       Faux backend (navigateur seulement)
│   └── styles.css
├── src-tauri/            Cœur Rust
│   ├── icons/            Icônes de l'application
│   └── src/
│       ├── store.rs        SQLite : schéma, recherche, versions, exports
│       ├── attachments.rs  Magasin d'images, sauvegarde .zip
│       ├── md_import.rs    Import d'un dossier Markdown
│       ├── commands.rs     Commandes Tauri
│       └── ai.rs           Claude / Gemini, Trousseau
├── docs/                 Captures d'écran des README
├── LICENSE               GNU AGPL-3.0
└── README.md / LISEZ-MOI.md
```

## Dépannage

| Symptôme | Piste |
|---|---|
| `Port 1420 is already in use` | Un autre `tauri dev` / `vite` tourne : `pkill -f vite`, ou fermez l'ancien |
| Erreur « clé refusée » | Clé invalide ou sans droits ; réenregistrez-la dans les Réglages |
| `cargo` : erreur sur `serde` | Après avoir modifié `Cargo.toml`, lancez `cargo build` (et pas seulement `cargo test`) |
| `cargo` : `linking with cc failed` / `tapi error: malformed file … unknown architecture` | Le SDK macOS par défaut est plus récent que l'éditeur de liens : mettez à jour les Command Line Tools (`softwareupdate --list`), ou compilez avec un SDK plus ancien, par ex. `SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk npm run tauri dev` |
| `cargo` : `failed to read plugin permissions … No such file or directory` | Le dossier du projet a été déplacé et `target/` pointe encore vers l'ancien chemin : `cd src-tauri && cargo clean` |

## Désinstallation de l'application
Supprimez le fichier `Notes Browser.app`, vérifiez que le répertoire est vide ou supprimé : 
`~/Library/Application Support/com.pulseware.notesbrowser/`

## Licence

<p><img src="src/assets/pulseware-logo.png" width="64" alt="Pulse-Ware"></p>

Emmanuel ROMAIN - 2026  
Pulse-Ware

GNU AGPL-3.0 — voir [`LICENSE`](LICENSE).