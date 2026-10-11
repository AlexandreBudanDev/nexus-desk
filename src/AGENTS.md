# Frontend (`src/`) — guide pour agents IA

Vue 3 + TypeScript + Tailwind 4 + Pinia. Lire d'abord [../AGENTS.md](../AGENTS.md).

## Carte des fichiers

| Fichier | Rôle |
| --- | --- |
| `main.ts` | Crée l'app, installe Pinia, importe `assets/style.css` |
| `App.vue` | Racine : état fenêtre (maximisé / plein écran), raccourci plein écran, fond animé, `WidgetGrid`, modale de réglages |
| `components/layout/TitleBar.vue` | Barre de titre custom. Deux gabarits : feux tricolores macOS / contrôles Windows-Linux. Purement présentationnel : émet `minimize`, `maximize`, `toggleFullscreen`, `close` |
| `components/layout/Header.vue` | Logo, date/heure (rafraîchies chaque seconde), mode « Organiser », bascule clair/sombre, ouverture des réglages |
| `components/layout/WidgetGrid.vue` | Grille des widgets et éditeur de disposition (gestes de déplacement et de redimensionnement) |
| `components/settings/SettingsModal.vue` | Couleur d'ambiance, affichage des widgets, interrupteur autostart (`@tauri-apps/plugin-autostart`) |
| `components/widgets/WidgetCard.vue` | Carte « verre » commune : prop `title` (sans titre → pas d'en-tête), prop `status` (`loading` / `error` → overlay), slots `header-actions` et défaut |
| `components/widgets/*Widget.vue` | Un widget par fichier, autonome, enveloppé dans `WidgetCard` |
| `components/widgets/CalendarConnectionsModal.vue` | Modale du widget calendrier : connexion Google / Microsoft, choix des agendas affichés, abonnements iCal |
| `widgets/registry.ts` | **Liste des widgets** : identifiant, titre, composant, place par défaut, tailles min/max |
| `widgets/layout.ts` | Géométrie de la grille, pure et testée (`layout.test.ts`) |
| `api/backend.ts` | `call()` (invoke Tauri) et `isTauri()` |
| `api/<module>.ts` | Contrat typé d'un module + implémentation Tauri + repli en mémoire pour le navigateur |
| `api/accounts.ts` | Comptes connectés et fournisseurs (partagé entre modules) ; son repli simule une connexion |
| `stores/theme.ts` | Couleur d'ambiance **et** mode clair/sombre. Seul endroit qui touche `<html>` (`data-theme`, classe `dark`) |
| `stores/widgets.ts` | Disposition, widgets masqués et mode « Organiser » (préférences locales) |
| `types/widget.ts` | `WidgetDefinition`, `WidgetStatus` |
| `assets/style.css` | Tailwind, variables de thème, classes sémantiques partagées |

## Grille et disposition

`components/layout/WidgetGrid.vue` rend une grille CSS `grid-cols-5 grid-rows-8` : l'en-tête sur
la première ligne, puis la **zone des widgets, 5 colonnes × 7 lignes**. Chaque widget y occupe un
rectangle `{ x, y, w, h }` en cellules (x de 0 à 4, y de 0 à 6).

- `widgets/registry.ts` donne à chaque widget sa place par défaut (`defaultRect`) et ses tailles
  autorisées (`limits` : `minW`, `minH`, `maxW`, `maxH`). Le minimum est la plus petite taille où
  le contenu reste utilisable.
- `stores/widgets.ts` conserve la disposition choisie et les widgets masqués, en `localStorage`.
  Une disposition enregistrée incohérente (chevauchement, widget inconnu) est remplacée par
  celle par défaut.
- `widgets/layout.ts` contient **toute la géométrie, sans Vue ni DOM** (collisions, déplacement,
  échange, redimensionnement, recherche d'une place libre). Elle est testée dans
  `widgets/layout.test.ts` : toute règle de placement se modifie et se teste là.
- Le mode « Organiser » (`isEditingLayout` du store, bouton de l'en-tête) pose sur chaque carte
  un calque qui capte les gestes : glisser pour déplacer, coin bas-droit pour redimensionner.
  Déposer sur un autre widget les **échange** si chacun accepte la taille de l'autre. Un geste
  refusé (hors limites, chevauchement) s'affiche en rouge et ne change rien. Échap quitte le mode.
- Pendant ce mode le contenu des widgets est inerte, mais **les composants ne sont pas remontés**
  quand ils changent de place : leur état est conservé.

Un widget doit rester lisible à **toutes** les tailles entre son minimum et son maximum : il peut
être large, étroit, haut ou bas selon le choix de l'utilisateur.

`WidgetCard` est en `overflow-hidden` : **tout ce qui dépasse de la carte est rogné**, y compris les
menus déroulants en `absolute`. Un widget doit avoir assez de lignes pour son contenu déplié
(une ligne ≈ 80 px à 1280×800), ou téléporter ses popovers et modales (`<Teleport to="body">`,
voir `CalendarConnectionsModal.vue`).

Les colonnes latérales ne font qu'environ 190 px de large utile : y prévoir des lignes compactes
et tronquées. Pour une liste défilante, la structure est `flex flex-col h-full min-h-0` puis une
zone `flex-grow min-h-0 overflow-y-auto custom-scrollbar`.

## Thème

Deux axes indépendants, tous deux gérés par `stores/theme.ts` et appliqués sur `<html>` dès la
création du store (avant le premier rendu, donc sans flash) :

- **Mode** : classe `dark` (variante Tailwind `dark:` déclarée via `@custom-variant` dans `style.css`).
  Il n'existe **pas** de variante `light:` : écrire le style clair par défaut puis `dark:…`.
- **Couleur d'ambiance** : attribut `data-theme` = `blue | green | red | yellow | purple`.

`style.css` définit les variables par combinaison : `--btn-bg`, `--btn-hover`, `--btn-shadow`,
`--theme-accent`, `--theme-glow` (par couleur) et `--app-bg`, `--card-bg`, `--card-header-bg`,
`--card-border`, `--modal-bg`, `--orb-1..3`, `--theme-border` (par mode, et par couleur en sombre).

Classes sémantiques globales à réutiliser plutôt que de coder une couleur en dur :
`btn-theme-primary`, `theme-tab-active`, `theme-accent-text`, `theme-accent-hover`,
`theme-badge-dot`, `theme-accent-ring`, `custom-scrollbar`.

Ajouter une couleur : entrée dans `COLOR_PRESETS` + type `ColorPresetId` (`theme.ts`), puis blocs
`[data-theme="x"]` et `.dark[data-theme="x"]` dans `style.css`.

## Données

Les données métier (mémos, tâches, et tout futur module) passent par `api/<module>.ts` et sont
stockées en SQLite côté Rust. Un widget n'appelle jamais `invoke` ni `localStorage` directement
pour ses données.

`localStorage` reste réservé aux préférences d'affichage, propres à chaque machine :

| Clé | Contenu | Propriétaire |
| --- | --- | --- |
| `theme` | `dark` \| `light` (absente → préférence système) | `stores/theme.ts` |
| `nexus-desk-theme-color` | identifiant de couleur | `stores/theme.ts` |
| `nexus-desk-widgets-config` | JSON `{ disabled: string[], layout: { [id]: { x, y, w, h } } }` | `stores/widgets.ts` |

## Appels Tauri

- Toujours dans un `try/catch` avec `console.warn` : le frontend doit continuer à tourner dans un
  navigateur, où `getCurrentWindow()` et `invoke` lèvent une exception.
- Chaque nouvelle API (`win.xxx()`, plugin) exige sa permission dans
  `../src-tauri/capabilities/default.json`.
- `data-tauri-drag-region` gère déjà nativement le glisser **et le double-clic pour maximiser**.
  Ne pas ajouter de `@dblclick` qui maximise : les deux bascules s'annulent. L'attribut nu ne
  s'applique qu'aux clics directs sur l'élément (d'où les `pointer-events-none` sur le titre).
- L'état `isMaximized` / `isFullscreen` est resynchronisé par `onResized` dans `App.vue` ; passer
  par `checkWindowState()` plutôt que de le modifier à la main.

## Ajouter un module

Côté Rust d'abord (voir `../src-tauri/AGENTS.md`), puis :

1. `api/xxx.ts` : interface `XxxApi`, implémentation `tauriApi` (via `call`), repli `previewApi`
   en mémoire, et `export const xxxApi = isTauri() ? tauriApi : previewApi`. Modèle : `api/todos.ts`.
2. `components/widgets/XxxWidget.vue`, racine `<WidgetCard title="…" :status="status">` avec
   `status` à `loading` puis `success` ou `error` selon le chargement initial. Icône d'en-tête
   (lucide-vue-next) dans le slot `header-actions`.
3. Une entrée dans `widgets/registry.ts` avec `defaultRect` (une place libre de la disposition
   par défaut) et `limits`. Il apparaît alors dans la grille et dans les réglages. Vérifier le
   rendu à sa taille minimale et à sa taille maximale.
4. Textes d'interface en français, dates formatées en `fr-FR`.
5. Toute valeur dérivée de l'heure courante doit dépendre d'un `ref` rafraîchi par minuterie
   (l'app reste ouverte plusieurs jours) et la minuterie doit être nettoyée dans `onUnmounted`.
6. Les erreurs du backend sont de courts messages en anglais (`invalid input: …`,
   `fetch failed: …`) : les traduire en français côté widget pour les cas où l'utilisateur peut
   agir, comme `describeError` dans `CalendarConnectionsModal.vue`.
7. Un widget peut être démonté à tout moment (masqué depuis les réglages) : enregistrer ce qui
   est en attente dans `onUnmounted`, comme `MemoWidget.vue`.
