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

## Iterations (one commit each; each builds and passes `nix flake check`)

1. ✅ **Nix**: flake with dev shell, package (`buildRustPackage` + `libcosmicAppHook`), checks, overlay, `.envrc`.
2. ✅ **Tests first**: pure `moon` module with tests against published phases. Found one more bug:
   moontool's age/fraction use a mean month (age read 29d 12h at the true new moon). Now derived
   from the true lunation.
3. ✅ **App refactor** onto the module: per-tick view model, local time, runtime demo mode, clippy clean.
4. ✅ **Theme**: embedded symbolic phase icons tinted by the panel theme, `dbus-config`, tooltip.
5. ✅ **Locale**: system locale detection, plurals, localised dates, key-completeness test;
   `build.rs` so translation edits trigger a rebuild.
6. ✅ **Install**: applet desktop entry, metainfo, justfile, absolute Exec in Nix, README.
7. ✅ **libcosmic bump** (needed moontool 1.4), then transparent applet `style()` and
   `app_popup` as in upstream's example. Revert these two commits to go back to the old pin.

## Still open
- Verify on a live panel: icon tint in light/dark and with a translucent panel, popup position on
  each panel edge, and `just demo` to watch all 28 steps.
- Add a LICENSE file (metainfo says GPL-3.0-or-later; the icons are OFL-1.1).
- Respect COSMIC's 24h/12h setting (`com.system76.CosmicAppletTime`, `military_time`) instead
  of the per-language date format.
- CI (e.g. a GitHub Action running `nix flake check`).

## Out of scope for now (from notes.md)
- Sun calendar (solstices/equinoxes), full moon names, alternative icon sets.
- Flatpak packaging (COSMIC applets need the panel's Flatpak applet support; the current yml is a placeholder).
