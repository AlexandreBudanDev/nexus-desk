# 🛠️ Instructions de Refactoring UI/UX : Personal Cockpit

L'application de base est déjà fonctionnelle. L'objectif de cette session est de refondre entièrement le Layout (disposition) et l'UI (design) pour correspondre à un tableau de bord strict, fixe, avec une esthétique Apple Liquid Glass.

**Images de référence indispensables :** Base-toi sur les fichiers `image_c4f249.png` et `image_c4f64c.png` pour reproduire exactement l'esthétique (couleurs, ombres douces, blur, transparence, champs de saisie).

---

## 1. Configuration Globale de la Fenêtre (Tauri & CSS global)
* **Taille et contrôles :** Modifie `tauri.conf.json` pour que la fenêtre s'ouvre avec une taille généreuse (ex: 1280x800 ou 1440x900). **Restaure les contrôles de fenêtre natifs** du système (titre, boutons fermer/réduire/agrandir).
* **Scroll interdit :** Le conteneur principal de l'application (dans `App.vue` ou le layout principal) DOIT prendre exactement la taille de l'écran (`h-screen w-screen`) et bloquer tout défilement (`overflow-hidden`).

---

## 2. Thème (Dark Mode / Light Mode)
* Assure-toi que Tailwind est configuré avec `darkMode: 'class'`.
* Le thème par défaut doit s'aligner sur la préférence système de l'utilisateur (`window.matchMedia('(prefers-color-scheme: dark)')`).
* Ajoute un bouton bascule (icône Soleil/Lune) fonctionnel dans la barre d'en-tête pour forcer manuellement le changement.

---

## 3. Nouveau Layout Strict (CSS Grid)
Supprime l'ancien layout et remplace-le par une grille CSS stricte de **5 colonnes** et **8 lignes** (`grid-cols-5 grid-rows-8 gap-4 p-4` ou `p-6`). Les widgets existants doivent être enveloppés/modifiés pour s'adapter à ces emplacements exacts, sans aucun débordement :

* **Header Bar (Barre d'en-tête) :** 
  - Position : `col-span-5 row-span-1` (S'étend sur toute la largeur en haut).
  - Contenu : Doit inclure la date, l'heure et le bouton de thème.
* **Widget Mémos :** 
  - Position : Colonne 1, Lignes 2 à 4 (`col-start-1 col-span-1 row-start-2 row-span-3`).
* **Widget Calendrier :** 
  - Position : Colonne 1, Lignes 5 à 8 (`col-start-1 col-span-1 row-start-5 row-span-4`).
* **Widget IA (Barre de recherche/prompt) :** 
  - Position : Colonnes 2 à 4, Ligne 2 (`col-start-2 col-span-3 row-start-2 row-span-1`).
  - *L'espace en dessous (lignes 3 à 8, colonnes 2 à 4) doit rester vide pour le moment.*
* **Widget Tâches (To-Do) :** 
  - Position : Colonne 5, Lignes 2 à 4 (`col-start-5 col-span-1 row-start-2 row-span-3`).
* **Widget Boîte Mail :** 
  - Position : Colonne 5, Lignes 5 à 8 (`col-start-5 col-span-1 row-start-5 row-span-4`).

---

## 4. Refonte Graphique (Apple Liquid Glass)
Met à jour le style (classes Tailwind) des conteneurs de widgets existants :
* Remplace les fonds unis par un effet verre dépoli : `backdrop-blur-xl bg-white/10 dark:bg-black/20`.
* Applique des bordures fines : `border border-white/20 dark:border-white/10`.
* Arrondis fortement les angles (`rounded-2xl` ou `rounded-3xl` comme sur les images de référence).
* Applique des ombres douces et larges (`shadow-xl shadow-black/5`).