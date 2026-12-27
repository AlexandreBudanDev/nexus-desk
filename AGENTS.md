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
| Vérification et tests Rust | `cd src-tauri && cargo check && cargo test` |
| Tests frontend (logique pure) | `npm test` (Vitest) |
| Bundle de production | `npm run tauri:build` (ou `make build`) |

Il n'y a **ni linter, ni CI**. Les modules Rust ont des tests unitaires (`cargo test`, base SQLite
en mémoire) ; côté frontend seule la logique pure est testée (`npm test`), pas les composants.
La validation minimale avant commit est `npm run build` + `npm test` + `cargo test`, puis un
contrôle visuel (voir ci-dessous).

### ⚠️ Cibles Makefile destructrices

`make clean`, `make clean-all`, `make clean-data` et `make reinstall` **désinstallent l'app de
`/Applications` et suppriment les données utilisateur** (mémos, tâches, réglages stockés dans le
WebView). `make clean` n'est *pas* un simple nettoyage de build. Ne jamais les lancer sans
demande explicite de l'utilisateur. Pour ne nettoyer que le build : `make clean-bundle` ou `cargo clean`.

### Contrôle visuel

Le frontend tourne dans un navigateur classique : les appels fenêtre/plugins échouent proprement
(`console.warn`, pas de crash) et les données des modules passent par un repli en mémoire
(`src/api/*`, non persistant). Tester à **1280×800** (taille de la
fenêtre par défaut). `.claude/launch.json` déclare le serveur `vite` pour les outils de preview.
Ce mode ne valide **pas** : barre de titre/drag, plein écran, autostart, transparence, permissions,
ni les commandes Rust et la base de données.
Ces points demandent `npm run tauri:dev`.

## Architecture en bref

```
index.html → src/main.ts → App.vue
  ├─ TitleBar      barre de titre custom (fenêtre sans décorations)
  ├─ Header        logo, date/heure, bascule clair/sombre, bouton réglages
  ├─ WidgetGrid    grille 5×8 : en-tête + widgets de src/widgets/registry.ts, réorganisables
  └─ SettingsModal couleur d'ambiance, widgets affichés, lancement au démarrage

widget Vue → src/api/<module>.ts → commande Tauri → src-tauri/src/modules/<module>.rs → SQLite
```

- **Comptes connectés** (`src-tauri/src/accounts/`) : infrastructure partagée, pas un module. Elle
  gère la connexion aux fournisseurs et fournit aux modules un jeton d'accès valide. Un module qui
  lit une API (calendrier aujourd'hui, mail demain) passe par elle et ne voit jamais de jeton de
  renouvellement.

- **Monolithe modulaire, local d'abord.** Pas de serveur. Chaque fonctionnalité est un module :
  un fichier Rust (tables, migrations, commandes, tests) + un fichier `src/api/` + un widget.
  Les modules ne dépendent pas les uns des autres.
- **Les données métier vivent dans SQLite**, côté Rust (`nexus-desk.db` dans le dossier de données
  de l'app). Le frontend ne lit ni n'écrit jamais la base directement : il appelle les commandes du
  module. `localStorage` ne sert plus qu'aux préférences d'affichage propres à la machine.
- **Prêt pour une synchronisation future** (serveur prévu plus tard, pas maintenant) : chaque
  enregistrement a un `id` UUID, un `updated_at` et un `deleted_at` (suppression douce, la ligne
  reste). Ne pas faire de `DELETE` ni d'identifiants auto-incrémentés dans les tables métier.
- **Fenêtre** : `decorations: false`, `transparent: true`, coins arrondis dessinés en CSS, contrôles
  de fenêtre réimplémentés dans `TitleBar.vue`. Toute API fenêtre ou plugin appelée depuis le JS
  doit avoir sa permission dans `src-tauri/capabilities/default.json`, sinon elle échoue
  silencieusement. Les commandes de l'app elle-même n'ont pas besoin de permission.

## État réel des fonctionnalités

| Élément | État |
| --- | --- |
| Mémos, Tâches | Fonctionnels, persistés en SQLite via leurs modules Rust |
| Thème (clair/sombre + 5 couleurs) | Fonctionnel |
| Autostart | Fonctionnel (plugin Tauri) |
| Barre de titre, plein écran | Fonctionnel ; plein écran natif macOS à valider sur machine |
| Comptes connectés | Connexion Google par navigateur (OAuth, PKCE), plusieurs comptes possibles. Microsoft est codé et testé unitairement mais **retiré de l'interface** (inscription Azure trop lourde) : ses agendas passent par un lien iCal |
| Calendrier | Fonctionnel en lecture seule : agendas des comptes connectés + abonnements iCal (.ics), événements du jour, cache hors ligne |
| Mail | **Maquette** : données fictives, aucun backend |
| IA | **Maquette** : réponse simulée par `setTimeout`, pas de clés API ni d'appel réseau |
| Registre de widgets | Fonctionnel : widgets déclarés dans `src/widgets/registry.ts`, masquables depuis les réglages |
| Disposition des widgets | Fonctionnel : mode « Organiser » (bouton de l'en-tête) pour déplacer, échanger et redimensionner, avec taille min/max par widget |

Par défaut, la zone centrale basse de la grille est libre pour les prochains widgets.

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
- **Appels réseau et clés API (à venir)** : toujours depuis Rust, dans le module concerné, jamais
  depuis le WebView. Clés dans un stockage sécurisé (trousseau système), pas dans `localStorage`
  ni dans SQLite en clair.
- **Agent IA / tâches de fond (à venir)** : à écrire comme fonctions Rust indépendantes de la
  fenêtre, pour pouvoir être exécutées plus tard par un serveur sans réécriture.
- **Secrets** (jetons OAuth, identifiants des clients OAuth) : uniquement via `secrets.rs`, jamais
  dans SQLite ni `localStorage`, jamais renvoyés au frontend. Trousseau système en build de
  production ; **fichier `secrets.dev.json` en clair dans le dossier de données en build de dev**
  (le trousseau macOS redemanderait l'accès à chaque recompilation).
- **Identifiants OAuth** : chaque utilisateur crée ses propres clients chez Google et Microsoft et
  les saisit une fois dans l'app. Rien n'est embarqué dans le dépôt ni dans le binaire.
- **Liens de calendrier iCal** : une adresse privée contient un jeton secret. Elle est encore
  stockée en clair dans SQLite (jamais renvoyée au frontend, jamais dans une erreur). À déplacer
  dans `secrets.rs`.
- **iCloud** : pas d'OAuth chez Apple. Seul le lien iCal public fonctionne ; un accès CalDAV par
  mot de passe d'app reste à faire.
- **Limites du lecteur iCal** : `RDATE`, `EXRULE` et les définitions `VTIMEZONE` personnalisées ne
  sont pas gérés (les noms de fuseaux IANA et les noms Windows courants le sont).
- **Pas de taille minimale de fenêtre** : la grille 5×8 fixe se dégrade sous ~1100×700.
- Les libellés de modèles IA (`AiWidget.vue`) sont des valeurs de maquette obsolètes.
- **Logo** : `src/assets/nexus-logo.svg` est la source unique (interface, favicon et icônes).
  Après modification, régénérer les icônes avec `npx tauri icon src/assets/nexus-logo.svg`.
