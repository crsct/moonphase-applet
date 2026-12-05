# COSMIC Moonphase Applet

A moon phase applet for the COSMIC™ desktop.

- Panel icon showing the current phase in 28 steps. It's tinted like the other panel icons,
  so it follows your COSMIC theme (light, dark or custom).
- Hover for phase name and illumination. Click for the age of the moon, lunation, illumination
  and the dates of this lunation's new moon, quarters and full moon, in local time.
- English and German, picked from your system locale.

## Install

Pick one of the options below, then add the applet to a panel:
**Settings → Desktop → Panel (or Dock) → Configure panel applets → Add applet → Moon Phase**.

### NixOS (flake)

```nix
# flake.nix
inputs.moonphase-applet.url = "github:crsct/moonphase-applet";

# configuration.nix (with `inputs` passed via specialArgs)
nixpkgs.overlays = [ inputs.moonphase-applet.overlays.default ];
environment.systemPackages = [ pkgs.cosmic-applet-moonphase ];
```

With home-manager, put the package in `home.packages` instead.

### Nix on another distribution

```sh
nix profile install github:crsct/moonphase-applet
# Make the applet visible to the panel (the desktop file points at the Nix store binary):
mkdir -p ~/.local/share/applications
ln -sf ~/.nix-profile/share/applications/com.github.crsct.cosmic-applet-moonphase.desktop \
       ~/.local/share/applications/
```

To update, run `nix profile upgrade <name>` (the name is shown by `nix profile list`), then log
out and back in so the panel restarts the applet.

### From source

The tested way to get the build dependencies is the Nix dev shell (`nix develop`, or `direnv allow`
with [nix-direnv](https://github.com/nix-community/nix-direnv)). Without Nix you need Rust ≥ 1.85,
[`just`](https://github.com/casey/just), `pkg-config`, and the development packages for
xkbcommon, udev and dbus. For example:

| Distribution  | Packages                                                                                      |
| ------------- | --------------------------------------------------------------------------------------------- |
| Fedora        | `cargo just pkgconf-pkg-config libxkbcommon-devel systemd-devel dbus-devel`                   |
| Debian/Ubuntu | `cargo just pkg-config libxkbcommon-dev libudev-dev libdbus-1-dev`                            |

```sh
just build-release
sudo just install          # to /usr/local; `sudo just prefix=/usr install` for /usr
```

Uninstall with `sudo just uninstall` (use the same `prefix`).

### Upgrading from an older manual install

Older versions needed the phase icons copied into the icon theme by hand and installed a
different desktop file. Remove the leftovers so the panel doesn't start two copies:

```sh
sudo rm -f /usr/bin/cosmic-applet-moonphase \
  /usr/share/applications/com.github.crsct.cosmic-applet-moonphase.desktop \
  /usr/share/applications/com.github.crsct.CosmicAppletMoonphase.desktop \
  /usr/share/appdata/com.github.crsct.cosmic-applet-moonphase.metainfo.xml \
  /usr/share/icons/hicolor/scalable/apps/wi-moon-*.svg
```

## Development

```sh
nix develop          # or: direnv allow
just test            # unit tests
just check           # clippy (pedantic)
just demo            # run outside the panel, fast-forwarding through a lunation
nix flake check      # Nix build including tests
```

After changing `Cargo.lock`, run `just nix-hash` to update `cargoHash` in `nix/package.nix`.

Translations live in `src/locales/*.yml`. A test checks that every locale has every key.

See [docs/PLAN.md](docs/PLAN.md) for the refactor plan and open ideas.

## License

GPL-3.0-or-later, see [LICENSE](LICENSE). The bundled phase icons are under the SIL OFL 1.1.

## Credits

- Phase icons: [Weather Icons](https://github.com/erikflowers/weather-icons) by Erik Flowers,
  licensed under the [SIL OFL 1.1](https://scripts.sil.org/OFL).
- Astronomical calculations: [moontool](https://crates.io/crates/moontool).
