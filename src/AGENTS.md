# Frontend (`src/`) — guide pour agents IA

Vue 3 + TypeScript + Tailwind 4 + Pinia. Lire d'abord [../AGENTS.md](../AGENTS.md).

## Carte des fichiers

| Fichier | Rôle |
| --- | --- |
| `main.ts` | Crée l'app, installe Pinia, importe `assets/style.css` |
| `App.vue` | Racine : état fenêtre (maximisé / plein écran), raccourci plein écran, fond animé, grille des widgets, modale de réglages |
| `components/layout/TitleBar.vue` | Barre de titre custom. Deux gabarits : feux tricolores macOS / contrôles Windows-Linux. Purement présentationnel : émet `minimize`, `maximize`, `toggleFullscreen`, `close` |
| `components/layout/Header.vue` | Logo, date/heure (rafraîchies chaque seconde), bascule clair/sombre, ouverture des réglages |
| `components/settings/SettingsModal.vue` | Choix de la couleur d'ambiance, interrupteur autostart (`@tauri-apps/plugin-autostart`) |
| `components/widgets/WidgetCard.vue` | Carte « verre » commune : prop `title` (sans titre → pas d'en-tête), prop `status` (`loading` / `error` → overlay), slots `header-actions` et défaut |
| `components/widgets/*Widget.vue` | Un widget par fichier, autonome, enveloppé dans `WidgetCard` |
| `stores/theme.ts` | Couleur d'ambiance **et** mode clair/sombre. Seul endroit qui touche `<html>` (`data-theme`, classe `dark`) |
| `stores/widgets.ts`, `types/widget.ts` | Registre de widgets (activation, ordre) — **écrit mais branché nulle part** |
| `assets/style.css` | Tailwind, variables de thème, classes sémantiques partagées |

## Grille

`App.vue` : `grid grid-cols-5 grid-rows-8`. Le placement se fait par classes passées au widget
(`col-start-* col-span-* row-start-* row-span-*`), qui retombent sur la racine de `WidgetCard`.

| Zone | Colonnes | Lignes |
| --- | --- | --- |
| Header | 1–5 | 1 |
| Memo / Calendar | 1 | 2–4 / 5–8 |
| Ai | 2–4 | 2–4 |
| *(libre)* | 2–4 | 5–8 |
| Todo / Mail | 5 | 2–4 / 5–8 |

`WidgetCard` est en `overflow-hidden` : **tout ce qui dépasse de la carte est rogné**, y compris les
menus déroulants en `absolute`. Un widget doit avoir assez de lignes pour son contenu déplié
(une ligne ≈ 80 px à 1280×800), ou téléporter ses popovers (`<Teleport to="body">`).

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

## Clés `localStorage`

| Clé | Contenu | Propriétaire |
| --- | --- | --- |
| `theme` | `dark` \| `light` (absente → préférence système) | `stores/theme.ts` |
| `nexus-desk-theme-color` | identifiant de couleur | `stores/theme.ts` |
| `nexus-desk-memo-content` | texte brut | `MemoWidget.vue` |
| `nexus-desk-todos` | JSON `{ id, text, completed }[]` | `TodoWidget.vue` |
| `nexus-desk-calendar-url` | URL iCal (non exploitée) | `CalendarWidget.vue` |
| `nexus-desk-widgets-config` | JSON `WidgetConfig[]` | `stores/widgets.ts` (inutilisé) |

Renommer une clé ou changer son format fait perdre les données existantes : prévoir une migration.

## Appels Tauri

- Toujours dans un `try/catch` avec `console.warn` : le frontend doit continuer à tourner dans un
  navigateur, où `getCurrentWindow()` lève une exception.
- Chaque nouvelle API (`win.xxx()`, plugin) exige sa permission dans
  `../src-tauri/capabilities/default.json`.
- `data-tauri-drag-region` gère déjà nativement le glisser **et le double-clic pour maximiser**.
  Ne pas ajouter de `@dblclick` qui maximise : les deux bascules s'annulent. L'attribut nu ne
  s'applique qu'aux clics directs sur l'élément (d'où les `pointer-events-none` sur le titre).
- L'état `isMaximized` / `isFullscreen` est resynchronisé par `onResized` dans `App.vue` ; passer
  par `checkWindowState()` plutôt que de le modifier à la main.

## Ajouter un widget

1. Créer `components/widgets/XxxWidget.vue`, racine `<WidgetCard title="…">`, icône d'en-tête
   (lucide-vue-next) dans le slot `header-actions`.
2. État local en `ref`, chargement dans `onMounted`, persistance par `watch` vers une clé
   `nexus-desk-xxx` (l'ajouter au tableau ci-dessus).
3. Le placer dans la grille de `App.vue`.
4. Textes d'interface en français, dates formatées en `fr-FR`.
5. Toute valeur dérivée de l'heure courante doit dépendre d'un `ref` rafraîchi par minuterie
   (l'app reste ouverte plusieurs jours) et la minuterie doit être nettoyée dans `onUnmounted`.
