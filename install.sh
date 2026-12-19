#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$(readlink -f "$0")")"

app=plasma-kitsu
id=io.github.reakjra.kitsu
data=${XDG_DATA_HOME:-$HOME/.local/share}
binary=$HOME/.local/bin/$app
launcher=$data/applications/$id.desktop
icon=$data/icons/hicolor/512x512/apps/$id.png
kwin_script=$data/kwin/scripts/$app
autostart=${XDG_CONFIG_HOME:-$HOME/.config}/autostart/$id.desktop

die() {
    echo "$*" >&2
    exit 1
}

ask() {
    local reply
    read -rp "$1 [Y/n] " reply || reply=
    [[ ! $reply =~ ^[Nn] ]]
}

check_requirements() {
    local missing=() tool module modules
    for tool in cargo c++ qmake6 spectacle; do
        command -v "$tool" >/dev/null || missing+=("$tool")
    done
    if command -v qmake6 >/dev/null; then
        modules=$(qmake6 -query QT_INSTALL_QML)/org/kde
        for module in kirigami kirigamiaddons/formcard kirigamiaddons/settings kitemmodels \
            kquickcontrolsaddons layershell plasma/private/mpris plasma/private/volume; do
            [[ -d $modules/$module ]] || missing+=("QML module org.kde.${module//\//.}")
        done
    fi
    if ((${#missing[@]})); then
        printf 'Missing: %s\n' "${missing[@]}" >&2
        die "Install these with your package manager and try again."
    fi

    for tool in "tesseract:screen translator" "trans:screen translator" "cava:audio visualizer"; do
        command -v "${tool%%:*}" >/dev/null || echo "Optional: ${tool%%:*} is missing (${tool#*:})"
    done
}

install_launcher() {
    local source=packaging/$id.desktop action section name shortcut
    local edits=(-e "s|^Exec=$app|Exec=$binary|")
    for action in Glyphs Translate Color Overlay; do
        section="/^\[Desktop Action $action\]/,/^$/"
        name=$(sed -n "$section s/^Name=//p" "$source")
        shortcut=$(sed -n "$section s/^X-KDE-Shortcuts=//p" "$source")
        ask "Use $shortcut for $name?" || edits+=(-e "$section s/^X-KDE-Shortcuts=.*/X-KDE-Shortcuts=none/")
    done
    mkdir -p "$(dirname "$launcher")"
    sed "${edits[@]}" "$source" >"$launcher"
}

install_autostart() {
    if ask "Start Kitsu at login?"; then
        mkdir -p "$(dirname "$autostart")"
        sed "s|^Exec=$app|Exec=$binary|" "packaging/$id.autostart.desktop" >"$autostart"
    else
        rm -f "$autostart"
    fi
}

kwin_scripting() {
    dbus-send --session --print-reply --dest=org.kde.KWin /Scripting "org.kde.kwin.Scripting.$1" "${@:2}" \
        >/dev/null 2>&1 || true
}

refresh_plasma() {
    kwin_scripting unloadScript "string:$app"
    kwin_scripting start
    kbuildsycoca6 2>/dev/null || true
}

stop_running() {
    pkill -x "$app" || return 0
    for _ in {1..50}; do
        pgrep -x "$app" >/dev/null || return 0
        sleep 0.1
    done
    die "Kitsu is still running. Close it and try again."
}

install_app() {
    [[ ! -e /usr/share/applications/$id.desktop ]] ||
        die "Kitsu is already installed as a package. Remove it first."
    check_requirements
    cargo build --release --locked --target-dir target

    install -Dm755 "target/release/$app" "$binary"
    install -Dm644 "packaging/$id.png" "$icon"
    install -Dm644 kwin-script/metadata.json "$kwin_script/metadata.json"
    install -Dm644 kwin-script/contents/code/main.js "$kwin_script/contents/code/main.js"
    install_launcher
    install_autostart
    refresh_plasma

    stop_running
    setsid -f "$binary" --background >/dev/null 2>&1
    echo "Kitsu is installed. Shortcuts can be changed in System Settings."
}

uninstall_app() {
    stop_running
    rm -f "$binary" "$launcher" "$icon" "$autostart"
    rm -rf "$kwin_script"
    refresh_plasma
    echo "Kitsu is removed. Your settings and notes were kept."
}

case ${1-} in
"") install_app ;;
--uninstall) uninstall_app ;;
*) die "Usage: $0 [--uninstall]" ;;
esac
