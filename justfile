name := 'cosmic-applet-moonphase'
appid := 'com.github.crsct.cosmic-applet-moonphase'

# Install root (for packaging, e.g. `just rootdir=$pkgdir prefix=/usr install`).
rootdir := ''
# /usr/local for manual installs; distro packages and the Nix flake set their own prefix.
prefix := '/usr/local'

base-dir := absolute_path(clean(rootdir / prefix))
share-dir := base-dir / 'share'

bin-src := 'target' / 'release' / name
bin-dst := base-dir / 'bin' / name

desktop := appid + '.desktop'
desktop-src := 'resources' / desktop
desktop-dst := share-dir / 'applications' / desktop

metainfo := appid + '.metainfo.xml'
metainfo-src := 'resources' / metainfo
metainfo-dst := share-dir / 'metainfo' / metainfo

icon := 'icons' / 'hicolor' / 'scalable' / 'apps' / appid + '.svg'
icon-src := 'resources' / icon
icon-dst := share-dir / icon

# Default recipe which runs `just build-release`
default: build-release

# Runs `cargo clean`
clean:
    cargo clean

# Compiles with debug profile
build-debug *args:
    cargo build {{args}}

# Compiles with release profile
build-release *args: (build-debug '--release' args)

# Runs the unit tests
test *args:
    cargo test {{args}}

# Runs a clippy check
check *args:
    cargo clippy --all-targets {{args}} -- -W clippy::pedantic

# Runs the applet outside the panel; `just demo` fast-forwards through a lunation
run *args:
    env RUST_BACKTRACE=full cargo run --release {{args}}

demo *args:
    env MOONPHASE_DEMO=1 RUST_BACKTRACE=full cargo run --release {{args}}

# Installs files (the phase icons are embedded in the binary)
install:
    install -Dm0755 {{bin-src}} {{bin-dst}}
    install -Dm0644 {{desktop-src}} {{desktop-dst}}
    install -Dm0644 {{metainfo-src}} {{metainfo-dst}}
    install -Dm0644 {{icon-src}} {{icon-dst}}

# Uninstalls installed files
uninstall:
    rm -f {{bin-dst}} {{desktop-dst}} {{metainfo-dst}} {{icon-dst}}

# Updates cargoHash in nix/package.nix after Cargo.lock changed
nix-hash:
    #!/usr/bin/env bash
    set -euo pipefail
    sed -i 's|cargoHash = "[^"]*";|cargoHash = lib.fakeHash;|' nix/package.nix
    hash=$(nix build .#default.cargoDeps --no-link 2>&1 | grep -oP 'got:\s+\Ksha256-\S+' || true)
    if [ -z "$hash" ]; then
        git checkout -- nix/package.nix
        echo "could not determine hash (see nix build .#default.cargoDeps)" >&2
        exit 1
    fi
    sed -i "s|cargoHash = lib.fakeHash;|cargoHash = \"$hash\";|" nix/package.nix
    echo "cargoHash = $hash"
