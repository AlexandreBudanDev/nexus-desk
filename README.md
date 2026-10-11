# Nexus Desk

Tableau de bord de bureau personnel au style « Liquid Glass » : mémos, tâches, calendrier,
boîte de réception et prompt IA dans une seule fenêtre. Construit avec Tauri 2, Vue 3,
TypeScript, Tailwind CSS 4 et Pinia. Cibles : macOS et Windows.

> Les widgets Mail et IA sont pour l'instant des maquettes (données fictives).

## Prérequis

- Node.js 22+ et npm
- Rust (stable) et les [prérequis Tauri](https://tauri.app/start/prerequisites/) de votre système

## Démarrage

```bash
npm install
npm run tauri:dev
```

| Commande | Effet |
| --- | --- |
| `npm run tauri:dev` | Application native en mode développement |
| `npm run dev` | Frontend seul sur http://localhost:1420 |
| `npm run build` | Vérification de types et build du frontend |
| `npm test` | Tests de la logique frontend |
| `cd src-tauri && cargo test` | Tests des modules Rust |
| `npm run tauri:build` | Bundle de production |

Un `Makefile` enveloppe ces commandes (`make help`). Attention : `make clean`, `make clean-data`
et `make reinstall` désinstallent l'application et suppriment ses données locales.

## Documentation

L'architecture, les conventions et les pièges connus sont décrits dans [AGENTS.md](AGENTS.md),
[src/AGENTS.md](src/AGENTS.md) et [src-tauri/AGENTS.md](src-tauri/AGENTS.md).
