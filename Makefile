# Makefile for Nexus Desk (Tauri App)

APP_NAME = tauri-app
APP_ID = com.alex.tauri-app

.PHONY: help dev build install uninstall clean clean-data clean-bundle clean-all reinstall

## Afficher l'aide
help:
	@echo "Commandes disponibles :"
	@echo "  make dev          - Lancer l'application en mode développement"
	@echo "  make build        - Compiler l'application et générer les bundles (deb, AppImage)"
	@echo "  make install      - Installer le paquet .deb compilé sur le système"
	@echo "  make uninstall    - Désinstaller le paquet du système"
	@echo "  make clean-data   - Supprimer les données locales / stockage de l'app (~/.local/share)"
	@echo "  make clean-bundle - Supprimer les bundles générés dans target/"
	@echo "  make clean-all    - Désinstaller l'app, nettoyer les données locales et les bundles"
	@echo "  make reinstall    - Nettoyer, recompiler et réinstaller l'application"

## Lancement en dev
dev:
	npm run tauri dev

## Compilation du bundle de production
build:
	npm run tauri build

## Installation du paquet .deb
install:
	@DEB_FILE=$$(ls -1 src-tauri/target/release/bundle/deb/$(APP_NAME)_*.deb 2>/dev/null | tail -n 1); \
	if [ -n "$$DEB_FILE" ]; then \
		echo "Installation de $$DEB_FILE..."; \
		sudo dpkg -i "$$DEB_FILE"; \
	else \
		echo "Erreur : Aucun fichier .deb trouvé dans src-tauri/target/release/bundle/deb/. Exécutez 'make build' d'abord."; \
		exit 1; \
	fi

## Désinstallation du paquet du système
uninstall:
	@echo "Désinstallation de $(APP_NAME)..."
	-sudo dpkg -r $(APP_NAME)

## Nettoyage des données utilisateur locales
clean-data:
	@echo "Suppression des données locales (~/.local/share/$(APP_ID))..."
	rm -rf ~/.local/share/$(APP_ID)

## Nettoyage des bundles de build
clean-bundle:
	@echo "Suppression des bundles dans target/release/bundle/..."
	rm -rf src-tauri/target/release/bundle/

## Nettoyage complet (Désinstallation + suppression données locales + suppression bundles)
clean-all: uninstall clean-data clean-bundle
	@echo "Nettoyage complet terminé !"

## Raccourci pour clean-all
clean: clean-all

## Recompilation et réinstallation propre
reinstall: clean-all build install
