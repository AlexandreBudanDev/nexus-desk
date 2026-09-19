# Makefile for Nexus Desk (Tauri App)

APP_NAME = tauri-app
APP_ID = com.alex.tauri-app

ifeq ($(OS),Windows_NT)
	DETECTED_OS := Windows
else
	UNAME_S := $(shell uname -s)
	ifeq ($(UNAME_S),Darwin)
		DETECTED_OS := macOS
	else
		DETECTED_OS := Linux
	endif
endif

.PHONY: help dev build install uninstall clean clean-data clean-bundle clean-all reinstall open

## Afficher l'aide
help:
	@echo "Système détecté : $(DETECTED_OS)"
	@echo "Commandes disponibles :"
	@echo "  make dev          - Lancer l'application en mode développement"
	@echo "  make build        - Compiler l'application et générer les bundles"
	@echo "  make install      - Installer l'application (.app sous macOS, .exe/.msi sous Windows, .deb sous Linux)"
	@echo "  make uninstall    - Désinstaller l'application du système"
	@echo "  make open         - Lancer l'application"
	@echo "  make clean-data   - Supprimer les données locales / stockage de l'app"
	@echo "  make clean-bundle - Supprimer les bundles générés dans target/"
	@echo "  make clean-all    - Nettoyer les données locales et les bundles de build"
	@echo "  make reinstall    - Nettoyer, recompiler et réinstaller l'application"

## Lancement en dev
dev:
	npm run tauri dev

## Compilation du bundle de production
build:
	npm run tauri build

## Installation de l'application
install:
ifeq ($(DETECTED_OS),macOS)
	@APP_FILE=$$(ls -d src-tauri/target/release/bundle/macos/*.app 2>/dev/null | tail -n 1); \
	if [ -n "$$APP_FILE" ]; then \
		APP_BASENAME=$$(basename "$$APP_FILE"); \
		echo "Installation de $$APP_BASENAME dans /Applications..."; \
		rm -rf "/Applications/$$APP_BASENAME"; \
		cp -R "$$APP_FILE" /Applications/; \
		echo "Installation terminée : /Applications/$$APP_BASENAME"; \
	else \
		echo "Erreur : Aucun fichier .app trouvé dans src-tauri/target/release/bundle/macos/. Exécutez 'make build' d'abord."; \
		exit 1; \
	fi
else ifeq ($(DETECTED_OS),Windows)
	@INSTALLER=$$(ls -1 src-tauri/target/release/bundle/nsis/*_setup.exe src-tauri/target/release/bundle/msi/*.msi 2>/dev/null | tail -n 1); \
	if [ -n "$$INSTALLER" ]; then \
		echo "Lancement de l'installateur Windows $$INSTALLER..."; \
		cmd.exe /c start "" "$$INSTALLER"; \
	elif [ -f "src-tauri/target/release/$(APP_NAME).exe" ]; then \
		echo "Exécutable trouvé dans src-tauri/target/release/$(APP_NAME).exe"; \
	else \
		echo "Erreur : Aucun installeur ou binaire Windows trouvé. Exécutez 'make build' d'abord."; \
		exit 1; \
	fi
else
	@DEB_FILE=$$(ls -1 src-tauri/target/release/bundle/deb/$(APP_NAME)_*.deb 2>/dev/null | tail -n 1); \
	if [ -n "$$DEB_FILE" ]; then \
		echo "Installation de $$DEB_FILE..."; \
		sudo dpkg -i "$$DEB_FILE"; \
	else \
		echo "Erreur : Aucun fichier .deb trouvé dans src-tauri/target/release/bundle/deb/. Exécutez 'make build' d'abord."; \
		exit 1; \
	fi
endif

## Désinstallation de l'application
uninstall:
ifeq ($(DETECTED_OS),macOS)
	@echo "Désinstallation de $(APP_NAME) de /Applications..."
	@rm -rf "/Applications/$(APP_NAME).app" "/Applications/Nexus Desk.app"
	@echo "Désinstallation terminée."
else ifeq ($(DETECTED_OS),Windows)
	@echo "Sous Windows, veuillez désinstaller l'application via 'Paramètres > Applications installées'."
else
	@echo "Désinstallation de $(APP_NAME)..."
	-sudo dpkg -r $(APP_NAME)
endif

## Lancer l'application
open:
ifeq ($(DETECTED_OS),macOS)
	@if [ -d "/Applications/$(APP_NAME).app" ]; then \
		open "/Applications/$(APP_NAME).app"; \
	elif [ -d "/Applications/Nexus Desk.app" ]; then \
		open "/Applications/Nexus Desk.app"; \
	elif [ -d "src-tauri/target/release/bundle/macos/$(APP_NAME).app" ]; then \
		open "src-tauri/target/release/bundle/macos/$(APP_NAME).app"; \
	else \
		echo "Erreur : Application non trouvée. Lancez 'make build' ou 'make install'."; \
	fi
else ifeq ($(DETECTED_OS),Windows)
	@if [ -f "src-tauri/target/release/$(APP_NAME).exe" ]; then \
		cmd.exe /c start "" "src-tauri\\target\\release\\$(APP_NAME).exe"; \
	else \
		echo "Erreur : src-tauri/target/release/$(APP_NAME).exe introuvable. Lancez 'make build'."; \
	fi
else
	@which $(APP_NAME) >/dev/null 2>&1 && $(APP_NAME) & || ([ -f "src-tauri/target/release/$(APP_NAME)" ] && ./src-tauri/target/release/$(APP_NAME) & || echo "Erreur : Application introuvable.")
endif

## Nettoyage des données utilisateur locales
clean-data:
ifeq ($(DETECTED_OS),macOS)
	@echo "Suppression des données locales macOS..."
	rm -rf ~/Library/Application\ Support/$(APP_ID)
	rm -rf ~/Library/Caches/$(APP_ID)
	rm -rf ~/Library/Preferences/$(APP_ID).plist
	rm -rf ~/Library/WebKit/$(APP_ID)
	rm -rf ~/.local/share/$(APP_ID)
else ifeq ($(DETECTED_OS),Windows)
	@echo "Suppression des données locales Windows..."
	@powershell -Command "Remove-Item -Recurse -Force \"$$env:APPDATA\$(APP_ID)\" -ErrorAction SilentlyContinue; Remove-Item -Recurse -Force \"$$env:LOCALAPPDATA\$(APP_ID)\" -ErrorAction SilentlyContinue" 2>/dev/null || true
else
	@echo "Suppression des données locales Linux (~/.local/share/$(APP_ID))..."
	rm -rf ~/.local/share/$(APP_ID)
	rm -rf ~/.config/$(APP_ID)
endif

## Nettoyage des bundles de build
clean-bundle:
	@echo "Suppression des bundles dans target/release/bundle/..."
	rm -rf src-tauri/target/release/bundle/

## Nettoyage complet
clean-all: uninstall clean-data clean-bundle
	@echo "Nettoyage complet terminé !"

## Raccourci pour clean-all
clean: clean-all

## Recompilation et réinstallation propre
reinstall: clean-all build install
