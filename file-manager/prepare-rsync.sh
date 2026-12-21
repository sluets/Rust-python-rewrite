#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
root="$PWD/file-manager/.upstream"
package=rsync-3.5.2-3-x86_64.pkg.tar.zst
archive_hash=189c02261bb3cfc6d7b41f8bc750ce1d6c356032e22ea7176d747e7fcc485807
binary_hash=245d32392d01cab0f3e1fc358c600660a7e7001f304281eb372f962a62c31b0e
binary="$root/rsync-runtime/usr/bin/rsync"
mkdir -p "$root/packages" "$root/gpg" "$root/rsync-runtime"
chmod 700 "$root/gpg"
if [ -f "$binary" ] && printf '%s  %s\n' "$binary_hash" "$binary" | sha256sum -c -; then
    "$binary" --version | head -n 1
    exit 0
fi
if [ ! -f "$root/packages/$package" ] || [ ! -f "$root/packages/$package.sig" ]; then
    curl --fail --location --show-error --connect-timeout 15 --max-time 120 --output "$root/packages/$package" "https://archive.archlinux.org/packages/r/rsync/$package"
    curl --fail --location --show-error --connect-timeout 15 --max-time 120 --output "$root/packages/$package.sig" "https://archive.archlinux.org/packages/r/rsync/$package.sig"
fi
printf '%s  %s\n' "$archive_hash" "$root/packages/$package" | sha256sum -c -
if [ ! -f "$root/gpg/archlinux.gpg" ]; then
    gpg --batch --no-options --homedir "$root/gpg" --dearmor --output "$root/gpg/archlinux.gpg" /usr/share/pacman/keyrings/archlinux.gpg
fi
gpgv --homedir "$root/gpg" --keyring "$root/gpg/archlinux.gpg" "$root/packages/$package.sig" "$root/packages/$package"
bsdtar -xf "$root/packages/$package" -C "$root/rsync-runtime" usr/bin/rsync
printf '%s  %s\n' "$binary_hash" "$binary" | sha256sum -c -
"$binary" --version | head -n 1
