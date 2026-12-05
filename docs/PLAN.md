# Refactor plan

Status of the applet when this plan was written (libcosmic `a929829`, Oct 2025):

## Findings

### Build / install
- The Nix build (uncommitted crane flake) failed at `libudev-sys`: `udev` missing from `buildInputs` (see the old `error` log).
- `just install` installs only the app icon. None of the 28 `wi-moon-*` phase icons are installed, so the
  panel icon only works if they happen to be present in the icon theme.
- The desktop entry lacks `X-CosmicApplet=true` / `NoDisplay=true`, so COSMIC's panel settings don't list
  the applet, and it shows up in the app launcher as a normal app instead.
- Metainfo goes to the obsolete `share/appdata` dir; `uninstall` forgets the metainfo.
- `com.github.crsct.cosmic-applet-moonphase.yml` is a copy of the Flatpak hello-world manifest.
- README has no real install guide.

### Theme
- The phase icons are black-filled, full-colour SVGs looked up by name. On a dark panel they're black-on-dark.
  libcosmic recolours *symbolic* icon handles with the panel's `background.on` colour, which follows the
  COSMIC theme (light/dark and custom themes) live.
- `libcosmic` is built with `default-features = false` and without `dbus-config`, so theme/config changes
  are picked up by file watching rather than the settings daemon like other COSMIC applets.

### Correctness
- Full moon maps to the icon `wi-moon-full-moon`, which doesn't exist (the file is `wi-moon-full`).
- Crescent/gibbous icon steps are derived from "days until next phase" clamped to 1..=6, so the icon
  doesn't advance evenly through the lunation.
- Phase dates are moontool's UTC fields printed as if they were local time, without any timezone label.
- `rust_i18n::set_locale` is never called, so the German translation never activates.
- No plural handling ("1 days"), as noted in `notes.md`.

### Efficiency / code quality
- `println!` of the icon name every minute.
- `view_window` formats five dates and allocates strings on every redraw. Values only change once per tick.
- Five copy-pasted date rows; a `DEMO` compile-time const; unused `VERSION`/`space_xxxs`; clippy warnings.
- All logic lives inside the `Application` impl, so none of it is testable. There are 0 tests.

## Iterations (one commit each, each builds and passes tests)

1. **Nix**: flake with `devShells.default`, `packages.default` (`buildRustPackage` + `libcosmicAppHook`),
   `checks`, overlay, `.envrc`. ✅
2. **Tests first**: extract a pure `moon` module (icon index from lunation fraction, age breakdown,
   calendar refresh rule, local time conversion, locale detection) and write its tests against
   known astronomical dates *before* rewiring the app. These tests pin down the bugs listed above.
3. **Refactor the app onto the module**: precomputed view model per tick, no per-frame formatting,
   table-driven popup rows, runtime demo mode (`MOONPHASE_DEMO=1`), clippy-clean.
4. **COSMIC theme**: embed the phase icons in the binary as symbolic handles (recoloured by the
   panel theme, no install step needed), enable `dbus-config`, show a panel tooltip.
5. **Locale**: detect the system locale, plural-aware strings, a test that every locale has every key.
6. **Install**: fix the desktop entry, metainfo path, justfile install/uninstall. Then rewrite the
   README with Nix (flake / NixOS / home-manager) and `just` instructions and the icon attribution.
7. **(Optional) libcosmic bump** to current upstream, if it builds cleanly, as a separate commit you can drop.

## Out of scope for now (from notes.md)
- Sun calendar (solstices/equinoxes), full moon names, alternative icon sets.
- Flatpak packaging (COSMIC applets need the panel's Flatpak applet support; the current yml is a placeholder).
