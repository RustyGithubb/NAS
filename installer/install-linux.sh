#!/usr/bin/env bash
# Installe la console NAS pour l'utilisateur courant (sans droits root), depuis l'archive Linux extraite :
#   tar xJf nas-console-x86_64-unknown-linux-gnu.tar.xz
#   ./nas-console-x86_64-unknown-linux-gnu/install-linux.sh
# - exécutable : ~/.local/bin/nas-console (dossier modifiable : la mise à jour depuis l'app fonctionne)
# - lanceur    : ~/.local/share/applications/NAS.desktop (nommé comme l'identifiant de fenêtre « NAS »)
# - icône      : ~/.local/share/icons/hicolor/256x256/apps/nas-console.png
# Relançable sans risque. Les réglages (~/.config/NAS) et la clé d'accès (coffre du système) ne
# sont pas touchés.
set -eu

ici=$(cd "$(dirname "$0")" && pwd)
bin="$HOME/.local/bin"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
icons="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor"

[ -f "$ici/nas-console" ] || { echo "nas-console introuvable à côté de ce script ($ici)." >&2; exit 1; }

mkdir -p "$bin" "$apps" "$icons/256x256/apps"
install -m 755 "$ici/nas-console" "$bin/nas-console"
[ -f "$ici/logo.png" ] && install -m 644 "$ici/logo.png" "$icons/256x256/apps/nas-console.png"

cat > "$apps/NAS.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=NAS
Comment=Console de pilotage du serveur
Exec=$bin/nas-console
Icon=nas-console
Terminal=false
Categories=System;Network;
StartupWMClass=NAS
EOF

command -v update-desktop-database >/dev/null && update-desktop-database "$apps" || true
command -v gtk-update-icon-cache >/dev/null && gtk-update-icon-cache -q -t "$icons" || true

echo "Console NAS installée : $bin/nas-console"
case ":$PATH:" in *":$bin:"*) ;; *) echo "($bin n'est pas dans le PATH : lancez NAS depuis le menu des applications.)" ;; esac
