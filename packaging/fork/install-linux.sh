#!/usr/bin/env bash
# MailCraft from this fork on Linux (x86_64), for the user running it: no root, no compiling.
#
#   curl -fsSL https://raw.githubusercontent.com/Softhuby99/mailcraft/main/packaging/fork/install-linux.sh | bash
#
# Downloads the newest AppImage the fork's build published (the pre-release `fork-latest`,
# .github/workflows/fork-build.yml) and installs it with a launcher (`mailcraft`) and an entry in
# the applications menu. Run again to update; `--uninstall` takes it away again (the mail and
# settings in ~/.local/share/mailcraft stay).
set -euo pipefail

REPO="Softhuby99/mailcraft"
APP_DIR="$HOME/.local/share/mailcraft-app"
APPIMAGE="$APP_DIR/MailCraft.AppImage"
LAUNCHER="$HOME/.local/bin/mailcraft"
DESKTOP="$HOME/.local/share/applications/io.github.zidan44.MailCraft.desktop"
ICON="$HOME/.local/share/icons/hicolor/256x256/apps/io.github.zidan44.MailCraft.png"

say() { printf '==> %s\n' "$*"; }
fail() { printf 'Fehler: %s\n' "$*" >&2; exit 1; }

if [ "${1:-}" = "--uninstall" ]; then
  rm -f "$APPIMAGE" "$LAUNCHER" "$DESKTOP" "$ICON"
  rmdir "$APP_DIR" 2>/dev/null || true
  command -v update-desktop-database >/dev/null && update-desktop-database -q "$HOME/.local/share/applications" || true
  say "MailCraft ist entfernt (deine Mails und Einstellungen in ~/.local/share/mailcraft bleiben)."
  exit 0
fi

[ "$(uname -s)" = Linux ] || fail "dieses Skript ist für Linux."
[ "$(uname -m)" = x86_64 ] || fail "es gibt nur einen Build für x86_64, nicht für $(uname -m)."
command -v curl >/dev/null || fail "curl fehlt: sudo apt install curl"

say "Suche die neueste Version ..."
# The release's AppImage, whatever its name (with the version or without).
URL=$(curl -fsSL "https://api.github.com/repos/$REPO/releases/tags/fork-latest" \
  | grep -o '"browser_download_url": *"[^"]*\.AppImage"' | head -n1 | cut -d'"' -f4) || true
URL="${URL:-https://github.com/$REPO/releases/download/fork-latest/mailcraft-linux-x86_64.AppImage}"

mkdir -p "$APP_DIR" "$(dirname "$LAUNCHER")" "$(dirname "$DESKTOP")" "$(dirname "$ICON")"
TMP=$(mktemp "$APP_DIR/download.XXXXXX")
trap 'rm -f "$TMP"' EXIT

say "Lade MailCraft herunter ..."
curl -fL --progress-bar -o "$TMP" "$URL" || fail "Download fehlgeschlagen. Läuft gerade ein neuer Build? Dann in ein paar Minuten nochmal."
# A real AppImage is tens of megabytes; an error page is a few bytes.
[ "$(stat -c %s "$TMP")" -gt 1000000 ] || fail "die heruntergeladene Datei ist zu klein. Läuft gerade ein neuer Build? Dann in ein paar Minuten nochmal."
chmod 755 "$TMP"
mv -f "$TMP" "$APPIMAGE"
trap - EXIT

say "Richte MailCraft ein ..."
# Without FUSE an AppImage can't mount itself: it unpacks itself each start instead.
cat >"$LAUNCHER" <<EOF
#!/bin/sh
if ! command -v fusermount >/dev/null 2>&1 && ! command -v fusermount3 >/dev/null 2>&1; then
  export APPIMAGE_EXTRACT_AND_RUN=1
fi
exec "$APPIMAGE" "\$@"
EOF
chmod +x "$LAUNCHER"

curl -fsSL -o "$ICON" "https://raw.githubusercontent.com/$REPO/main/assets/app-icon/hicolor/256x256/apps/io.github.zidan44.MailCraft.png" || true

cat >"$DESKTOP" <<EOF
[Desktop Entry]
Type=Application
Name=MailCraft
GenericName=Email
Comment=Read, write and organise your email
Exec=$LAUNCHER %U
Icon=io.github.zidan44.MailCraft
Terminal=false
StartupNotify=false
StartupWMClass=io.github.zidan44.MailCraft
Categories=Network;Email;Office;
MimeType=x-scheme-handler/mailto;message/rfc822;text/calendar;text/vcard;
EOF
command -v update-desktop-database >/dev/null && update-desktop-database -q "$HOME/.local/share/applications" || true

say "Fertig. Starte MailCraft aus dem Anwendungsmenü oder mit: mailcraft"
say "Zum Aktualisieren dieses Skript einfach nochmal ausführen."
case ":$PATH:" in
  *":$HOME/.local/bin:"*) ;;
  *) say "(Der Befehl 'mailcraft' geht nach dem nächsten Anmelden; bis dahin: $LAUNCHER)" ;;
esac
