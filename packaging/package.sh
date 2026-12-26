#!/usr/bin/env bash
# Builds the release and packs it with its licences into dist/.
# On macOS, SIGN_IDENTITY holds the name of a "Developer ID Application" certificate. Without it
# the programs get an ad-hoc signature, and macOS warns when somebody opens a downloaded copy.
set -euo pipefail
cd "$(dirname "$0")/.."

name=$(sed -n 's/^name = "\(.*\)"/\1/p' Cargo.toml | head -1)
display_name="Belfry Agents"
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
target=$(rustc -vV | sed -n 's/^host: //p')
# One Mac package runs on Apple Silicon and Intel.
mac_targets=(aarch64-apple-darwin x86_64-apple-darwin)
exe=""
case "$target" in
    *-apple-darwin) target=universal-apple-darwin ;;
    *-windows-*) exe=.exe ;;
esac
folder="$name-$version-$target"
info_plist=packaging/macos/Info.plist
cargo_home="${CARGO_HOME:-$HOME/.cargo}"
features=()
if [ -f "$info_plist" ]; then
    features=(--features gui)
fi

sign() {
    if [ -n "${SIGN_IDENTITY:-}" ]; then
        codesign --force --options runtime --timestamp --sign "$SIGN_IDENTITY" "$1"
    else
        codesign --force --sign - "$1"
    fi
    codesign --verify --strict --verbose=2 "$1"
}

make_app() {
    local contents="dist/$folder/$display_name.app/Contents"
    mkdir -p "$contents/MacOS" "$contents/Resources"
    sed "s/@VERSION@/$version/g" "$info_plist" > "$contents/Info.plist"
    cp packaging/macos/icon.icns "$contents/Resources/icon.icns"
    cp THIRD_PARTY_LICENSES.txt LICENSE "$contents/Resources/"
    cp "$binary" "$contents/MacOS/$name"
}

home_folder=$HOME
source_folder=$PWD
if [ -n "$exe" ]; then
    # The compiler and the program write paths with "\", the shell with "/".
    home_folder=$(cygpath -w "$home_folder")
    source_folder=$(cygpath -w "$source_folder")
    cargo_home=$(cygpath -w "$cargo_home")
fi
# The compiler writes source paths into the program. They would name the home folder of the builder.
separator=$'\x1f'
export CARGO_ENCODED_RUSTFLAGS="--remap-path-prefix=$home_folder=/home$separator--remap-path-prefix=$cargo_home=/cargo$separator--remap-path-prefix=$source_folder=/source"
# The C compiler of Windows does not know this option.
if [ -z "$exe" ]; then
    path_map="-ffile-prefix-map=$HOME=/home -ffile-prefix-map=$cargo_home=/cargo -ffile-prefix-map=$PWD=/source"
    export CFLAGS="${CFLAGS:-} $path_map" CXXFLAGS="${CXXFLAGS:-} $path_map"
fi

out="${CARGO_TARGET_DIR:-target}"
if [ "$target" = universal-apple-darwin ]; then
    programs=()
    for mac_target in "${mac_targets[@]}"; do
        cargo build --release --locked --target "$mac_target" ${features[@]+"${features[@]}"}
        programs+=("$out/$mac_target/release/$name")
    done
    mkdir -p "$out/universal"
    binary="$out/universal/$name"
    lipo -create "${programs[@]}" -output "$binary"
else
    cargo build --release --locked ${features[@]+"${features[@]}"}
    binary="$out/release/$name$exe"
fi
# This name of the accessibility bus looks like the home folder of root. Not "grep -q", because an
# early exit would stop sed and make the pipe fail.
without_bus_name() { LC_ALL=C sed 's|/org/a11y/atspi/accessible/root/||g' "$binary"; }
for private_path in "$cargo_home" "$source_folder" "$home_folder"; do
    if without_bus_name | grep -aF -e "$private_path/" -e "$private_path\\" > /dev/null; then
        echo "$binary contains the path $private_path" >&2
        exit 1
    fi
done

rm -rf "dist/$folder"
mkdir -p "dist/$folder/assets/logo" "dist/$folder/docs"
cp "$binary" LICENSE THIRD_PARTY_LICENSES.txt README*.md CHANGELOG.md SECURITY.md "dist/$folder/"
mkdir -p "dist/$folder/docs"
cp docs/usage*.md "dist/$folder/docs/"
# The READMEs show these pictures.
cp assets/logo/logo.svg "dist/$folder/assets/logo/"
cp docs/*.png "dist/$folder/docs/"

if [ "$(uname)" = Darwin ]; then
    sign "dist/$folder/$name"
    if [ -f "$info_plist" ]; then
        make_app
        plutil -lint "dist/$folder/$display_name.app/Contents/Info.plist"
        sign "dist/$folder/$display_name.app"
    fi
    archive="$folder.zip"
    rm -f "dist/$archive"
    ditto -c -k --keepParent "dist/$folder" "dist/$archive"
elif [ -n "$exe" ]; then
    archive="$folder.zip"
    rm -f "dist/$archive"
    (cd dist && 7z a -bso0 "$archive" "$folder")
else
    if [ -d packaging/linux ]; then
        cp "packaging/linux/$name.desktop" "dist/$folder/"
        cp assets/logo/logo.svg "dist/$folder/$name.svg"
    fi
    archive="$folder.tar.gz"
    tar -C dist -czf "dist/$archive" "$folder"
fi
"dist/$folder/$name$exe" --version
echo "dist/$archive"
