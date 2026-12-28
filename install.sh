#!/bin/sh
# Installs rio for the current user on Linux. No administrator rights needed.
#   curl -fsSL https://raw.githubusercontent.com/gustavocoimbradev/rio/main/install.sh | sh
set -eu

main() {
    if [ -t 1 ]; then bold=$(printf '\033[1m') amber=$(printf '\033[33m') soft=$(printf '\033[90m') off=$(printf '\033[0m'); else bold='' amber='' soft='' off=''; fi
    printf '\n   %srio%s\n   %sMade for vibe coders%s\n\n' "$bold" "$off" "$amber" "$off"
    if [ "$(uname -s)" != Linux ] || [ "$(uname -m)" != x86_64 ]; then
        echo "   rio runs on Linux with an Intel or AMD processor of 64 bits. On Windows, use the installer."
        exit 1
    fi

    temp=$(mktemp -d)
    trap 'rm -rf "$temp"' EXIT
    from=https://github.com/gustavocoimbradev/rio/releases/latest/download/rio-linux
    echo "   Downloading..."
    if command -v curl >/dev/null; then curl -fsSL "$from" -o "$temp/rio"; else wget -qO "$temp/rio" "$from"; fi
    chmod +x "$temp/rio"
    "$temp/rio" --install

    echo "   rio is installed. It is in the menu, and .rio files open with a double-click."
    if ! ldconfig -p 2>/dev/null | grep -q 'libwebkit2gtk-4\.1\.so\.0' && ! ls /usr/lib*/libwebkit2gtk-4.1.so.0 /usr/lib/*/libwebkit2gtk-4.1.so.0 >/dev/null 2>&1; then
        if command -v apt-get >/dev/null; then get='sudo apt install libwebkit2gtk-4.1-0'
        elif command -v dnf >/dev/null; then get='sudo dnf install webkit2gtk4.1'
        elif command -v pacman >/dev/null; then get='sudo pacman -S webkit2gtk-4.1'
        elif command -v zypper >/dev/null; then get='sudo zypper install libwebkit2gtk-4_1-0'
        else get='install WebKitGTK 4.1'; fi
        printf '\n   Your apps will open in the browser. To give them a window of their own:\n   %s%s%s\n' "$bold" "$get" "$off"
    fi
    case ":$PATH:" in *":$HOME/.local/bin:"*) ;; *) printf '\n   %sTo use the rio command in the terminal, add ~/.local/bin to your PATH.%s\n' "$soft" "$off" ;; esac
    echo
}

main
