# Coque native (`src-tauri/`) — guide pour agents IA

Tauri 2 (Rust, édition 2021). Lire d'abord [../AGENTS.md](../AGENTS.md).

## Carte des fichiers

| Fichier | Rôle |
| --- | --- |
| `src/main.rs` | Point d'entrée, appelle `nexus_desk_lib::run()`. Ne pas retirer l'attribut `windows_subsystem` |
| `src/lib.rs` | `run()` : plugins `autostart` (LaunchAgent sur macOS) et `opener`, puis `setup` → ombre de fenêtre, Mica/Acrylic sous Windows |
| `tauri.conf.json` | Fenêtre `main` 1280×800, sans décorations, transparente ; `macOSPrivateApi: true` (requis pour la transparence) ; commandes de build front |
| `capabilities/default.json` | Permissions accordées à la fenêtre `main` |
| `Cargo.toml` | `window-vibrancy` n'est une dépendance que sous Windows |
| `icons/` | Icônes générées depuis le logo (`npx tauri icon src/assets/nexus-logo.svg`), ne pas éditer à la main |
| `gen/`, `target/` | Générés, ignorés par git |

Aucune commande `#[tauri::command]` n'existe : il n'y a pas de `invoke_handler`. Pour en ajouter
une, la déclarer dans `lib.rs`, l'enregistrer avec `.invoke_handler(tauri::generate_handler![…])`
et l'appeler côté front avec `invoke` de `@tauri-apps/api/core`.

## Permissions

Tauri 2 refuse toute API non listée. Actuellement : `core:default`, `opener:default`,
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
