# Nexus Desk — guide pour agents IA

Tableau de bord de bureau personnel (mémos, tâches, calendrier, mails, prompt IA) au style
« Liquid Glass ». Application **Tauri 2** (coque Rust) + **Vue 3 / TypeScript / Vite / Tailwind 4 / Pinia**.
Cibles : macOS et Windows (Linux pris en charge par le Makefile, peu testé).

Ce fichier est la source de vérité pour comprendre le projet sans tout relire. Détails par zone :
[src/AGENTS.md](src/AGENTS.md) (frontend) et [src-tauri/AGENTS.md](src-tauri/AGENTS.md) (coque native).
**Mets ces fichiers à jour dans le même commit que tout changement qui les rend faux.**

## Commandes

| Besoin | Commande |
| --- | --- |
| App complète en dev (fenêtre native) | `npm run tauri:dev` (ou `make dev`) |
| Frontend seul dans un navigateur | `npm run dev` → http://localhost:1420 (port fixe, `strictPort`) |
| Vérification de types + build front | `npm run build` (`vue-tsc --noEmit && vite build`) |
| Vérification Rust | `cd src-tauri && cargo check` |
| Bundle de production | `npm run tauri:build` (ou `make build`) |

Il n'y a **ni tests, ni linter, ni CI**. La validation minimale avant commit est
`npm run build` + `cargo check`, puis un contrôle visuel (voir ci-dessous).

### ⚠️ Cibles Makefile destructrices

`make clean`, `make clean-all`, `make clean-data` et `make reinstall` **désinstallent l'app de
`/Applications` et suppriment les données utilisateur** (mémos, tâches, réglages stockés dans le
WebView). `make clean` n'est *pas* un simple nettoyage de build. Ne jamais les lancer sans
demande explicite de l'utilisateur. Pour ne nettoyer que le build : `make clean-bundle` ou `cargo clean`.

### Contrôle visuel

Le frontend tourne dans un navigateur classique : les appels Tauri échouent proprement
(`console.warn`, pas de crash), tout le reste est fonctionnel. Tester à **1280×800** (taille de la
fenêtre par défaut). `.claude/launch.json` déclare le serveur `vite` pour les outils de preview.
Ce mode ne valide **pas** : barre de titre/drag, plein écran, autostart, transparence, permissions.
Ces points demandent `npm run tauri:dev`.

## Architecture en bref

```
index.html → src/main.ts → App.vue
  ├─ TitleBar      barre de titre custom (fenêtre sans décorations)
  ├─ Header        logo, date/heure, bascule clair/sombre, bouton réglages
  ├─ grille 5×8    Memo · Calendar · Ai · Todo · Mail (chacun dans un WidgetCard)
  └─ SettingsModal couleur d'ambiance, lancement au démarrage
src-tauri/         coque Rust : plugins autostart + opener, effets de fenêtre. Aucune commande métier.
```

- **Toute la logique est côté frontend.** Le Rust ne fait qu'ouvrir la fenêtre et charger les plugins.
- **Persistance = `localStorage` uniquement** (clés listées dans `src/AGENTS.md`). Pas de base, pas de fichier.
- **Fenêtre** : `decorations: false`, `transparent: true`, coins arrondis dessinés en CSS, contrôles
  de fenêtre réimplémentés dans `TitleBar.vue`. Toute API fenêtre appelée depuis le JS doit avoir
  sa permission dans `src-tauri/capabilities/default.json`, sinon elle échoue silencieusement
  (les erreurs sont attrapées et loguées en `console.warn`).

## État réel des fonctionnalités

| Élément | État |
| --- | --- |
| Mémos, Tâches | Fonctionnels, persistés en `localStorage` |
| Thème (clair/sombre + 5 couleurs) | Fonctionnel |
| Autostart | Fonctionnel (plugin Tauri) |
| Barre de titre, plein écran | Fonctionnel ; plein écran natif macOS à valider sur machine |
| Calendrier | **Maquette** : l'URL iCal est enregistrée mais jamais récupérée, événements codés en dur |
| Mail | **Maquette** : données fictives, aucun backend |
| IA | **Maquette** : réponse simulée par `setTimeout`, pas de clés API ni d'appel réseau |
| `stores/widgets.ts`, `types/widget.ts` | **Non utilisés** : registre de widgets prévu, jamais branché. La grille est codée en dur dans `App.vue` |

Zone centrale de la grille (colonnes 2–4, lignes 5–8) : vide, réservée aux prochains widgets.

## Conventions

- **Langue** : interface et commentaires de gabarit en français ; code, identifiants et messages
  de commit en anglais.
- **Git** : `main` (stable) ← `develop` (intégration) ← `feature/*`, `fix/*`, `chore/*`. PR vers `develop`.
  Commits au format Conventional Commits avec scope : `feat(theme): …`, `fix(tauri): …`, `style(ui): …`.
- **Vue** : SFC `<script setup lang="ts">`, Composition API, stores Pinia en syntaxe « setup ».
- **Style** : classes utilitaires Tailwind dans le template ; couleurs dépendantes du thème via
  variables CSS (`var(--card-bg)`…) et classes sémantiques `theme-*` définies dans `src/assets/style.css`.
- **TypeScript strict** avec `noUnusedLocals` / `noUnusedParameters` : un import inutilisé casse le build.

## Dette connue et points d'attention

- **Nommage** : nom affiché et bundle `Nexus Desk` (`productName`), binaire / crate / package npm
  `nexus-desk`, identifiant `com.alexandrebudan.nexusdesk`. L'identifiant détermine le dossier de
  données de l'app : **ne plus le changer**, sinon le `localStorage` des installations existantes
  est perdu. Le Makefile reprend ces valeurs (`APP_NAME`, `PRODUCT_NAME`, `APP_ID`).
- **`csp: null`** dans `tauri.conf.json` : aucune Content Security Policy. À définir avant d'ajouter
  des appels réseau ou de manipuler des clés API.
- **Clés API (à venir)** : ne pas les stocker dans `localStorage` ni les exposer au WebView ; faire
  les appels depuis Rust (commande Tauri) avec un stockage sécurisé (trousseau système).
- **Pas de taille minimale de fenêtre** : la grille 5×8 fixe se dégrade sous ~1100×700.
- Les libellés de modèles IA (`AiWidget.vue`) sont des valeurs de maquette obsolètes.
- **Logo** : `src/assets/nexus-logo.svg` est la source unique (interface, favicon et icônes).
  Après modification, régénérer les icônes avec `npx tauri icon src/assets/nexus-logo.svg`.
