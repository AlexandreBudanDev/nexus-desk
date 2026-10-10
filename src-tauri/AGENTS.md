# Coque native (`src-tauri/`) — guide pour agents IA

Tauri 2 (Rust, édition 2021). Lire d'abord [../AGENTS.md](../AGENTS.md).

## Carte des fichiers

| Fichier | Rôle |
| --- | --- |
| `src/main.rs` | Point d'entrée, appelle `nexus_desk_lib::run()`. Ne pas retirer l'attribut `windows_subsystem` |
| `src/lib.rs` | `run()` : plugins `autostart` et `opener`, `setup` (ouverture de la base, ombre de fenêtre, Mica/Acrylic sous Windows), liste des commandes |
| `src/db.rs` | `Db` (connexion SQLite partagée en état Tauri), exécution des migrations, `now_ms()`, `new_id()` |
| `src/error.rs` | `AppError` / `AppResult`, sérialisés en message texte pour le frontend |
| `src/modules/mod.rs` | Déclare les modules et agrège leurs migrations |
| `src/modules/<module>.rs` | Un module : migrations, fonctions sur `&Connection`, commandes, tests |
| `tauri.conf.json` | Fenêtre `main` 1280×800, sans décorations, transparente ; `macOSPrivateApi: true` (requis pour la transparence) ; commandes de build front |
| `capabilities/default.json` | Permissions accordées à la fenêtre `main` |
| `Cargo.toml` | `rusqlite` en `bundled` (SQLite compilé avec l'app) ; `window-vibrancy` seulement sous Windows |
| `icons/` | Icônes générées depuis le logo (`npx tauri icon src/assets/nexus-logo.svg`), ne pas éditer à la main |
| `gen/`, `target/` | Générés, ignorés par git |

## Base de données

- Fichier `nexus-desk.db` dans le dossier de données de l'app (macOS :
  `~/Library/Application Support/com.alexandrebudan.nexusdesk/`), mode WAL.
- **Migrations** : chaque module expose `MIGRATIONS`, une liste de `Migration { id, sql }` avec
  `id` au format `<module>/<nnnn>_<nom>`. Elles sont appliquées une seule fois au démarrage et
  notées dans la table `schema_migrations`. **Ne jamais modifier une migration déjà mergée** :
  ajouter une nouvelle entrée à la suite.
- **Colonnes obligatoires des tables métier** : `id TEXT PRIMARY KEY` (UUID via `new_id()`, ou
  identifiant fixe pour un enregistrement unique), `updated_at INTEGER NOT NULL` (`now_ms()`),
  `deleted_at INTEGER` (suppression douce). Pas de `DELETE`, pas d'`AUTOINCREMENT` : une
  synchronisation entre machines est prévue.

## Ajouter un module

1. `src/modules/xxx.rs`, sur le modèle de `todo.rs` :
   - `pub const MIGRATIONS` ;
   - la logique dans des fonctions privées prenant `&Connection` (testables sans Tauri) ;
   - des commandes fines `#[tauri::command(async)] pub fn xxx_action(db: State<'_, Db>, …) -> AppResult<T>`,
     préfixées par le nom du module ;
   - un bloc `#[cfg(test)]` utilisant `Db::in_memory(&[MIGRATIONS])`.
2. `modules/mod.rs` : `pub mod xxx;` et l'ajouter à `migrations()`.
3. `lib.rs` : ajouter les commandes à `generate_handler![…]`.
4. Côté frontend : `src/api/xxx.ts` puis le widget (voir `../src/AGENTS.md`).

Un module n'importe pas un autre module. Ce qui est commun va dans `db.rs` ou `error.rs`.
Les arguments de commande arrivent en camelCase côté JS et en snake_case côté Rust.

## Permissions

Tauri 2 refuse toute API de plugin ou de fenêtre non listée (les commandes de l'app, elles, sont
autorisées d'office). Actuellement : `core:default`, `opener:default`,
`autostart:allow-{enable,disable,is-enabled}` et, pour la fenêtre, `close`, `minimize`, `maximize`,
`unmaximize`, `toggle-maximize`, `is-maximized`, `set-fullscreen`, `is-fullscreen`, `start-dragging`.

Ajouter un plugin = trois endroits : dépendance `Cargo.toml` + `.plugin(...)` dans `lib.rs`,
paquet npm `@tauri-apps/plugin-*`, **et** ses permissions ici. L'oubli du troisième ne produit
aucune erreur de compilation, seulement un rejet à l'exécution. Les identifiants valides sont
dans `gen/schemas/desktop-schema.json` (régénéré par `cargo check`).

## Pièges

- **Cache de build et déplacement du projet** : `target/` contient des chemins absolus. Si le
  dossier du projet est déplacé, `cargo` échoue avec `failed to read plugin permissions: … No such
  file or directory` → `cargo clean`.
- **Icônes régénérées mais ancienne icône dans le Dock** : les icônes sont embarquées dans le
  binaire à la compilation et Cargo ne surveille pas `icons/`. Forcer une recompilation
  (`touch src-tauri/build.rs`), puis `killall Dock` si macOS garde l'ancienne en cache.
- Le code sous `#[cfg(target_os = "windows")]` n'est pas compilé sur macOS : `cargo check` local ne
  le valide pas.
- `transparent: true` + `decorations: false` : l'arrondi et la bordure sont dessinés par le
  frontend (`App.vue`), et retirés quand la fenêtre est maximisée ou en plein écran.
- Ne pas changer `identifier` (`com.alexandrebudan.nexusdesk`) : voir « Nommage » dans le guide racine.
