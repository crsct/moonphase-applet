{
  lib,
  stdenv,
  rustPlatform,
  just,
  libcosmicAppHook,
  pkg-config,
  dbus,
  udev,
}:

rustPlatform.buildRustPackage {
  pname = "cosmic-applet-moonphase";
  version = (lib.importTOML ../Cargo.toml).package.version;

  # Only what the build reads, so README/flake edits don't trigger rebuilds.
  src = lib.fileset.toSource {
    root = ../.;
    fileset = lib.fileset.unions [
      ../Cargo.toml
      ../Cargo.lock
      ../build.rs
      ../src
      ../resources
      ../justfile
    ];
  };

  # Update after changing Cargo.lock: set to lib.fakeHash, run `nix build`, copy the "got:" hash.
  cargoHash = "sha256-BvoY2Dp3+OI0AAJCN0svRFZAVEcI9oH6NNPcLWXoSpk=";

  # libcosmicAppHook links the libraries libcosmic/iced dlopen (EGL, xkbcommon, wayland, ...)
  # and wraps the binary with XDG_DATA_DIRS fallbacks for COSMIC themes and icons.
  nativeBuildInputs = [
    just
    pkg-config
    libcosmicAppHook
  ];
  buildInputs = [
    dbus
    udev
  ];

  # Build and install through the justfile so `nix build` and `just install` stay in sync.
  dontUseJustBuild = true;
  dontUseJustCheck = true;
  justFlags = [
    "--set"
    "prefix"
    (placeholder "out")
    "--set"
    "bin-src"
    "target/${stdenv.hostPlatform.rust.cargoShortTarget}/release/cosmic-applet-moonphase"
  ];

  # Absolute Exec path: the applet starts even when the panel's PATH doesn't include
  # the Nix profile (e.g. Nix on a non-NixOS distribution).
  postInstall = ''
    substituteInPlace $out/share/applications/*.desktop \
      --replace-fail "Exec=cosmic-applet-moonphase" "Exec=$out/bin/cosmic-applet-moonphase"
  '';

  meta = {
    description = "Moonphase applet for the COSMIC desktop";
    homepage = "https://github.com/crsct/moonphase-applet";
    license = lib.licenses.gpl3Plus;
    mainProgram = "cosmic-applet-moonphase";
    platforms = lib.platforms.linux;
  };
}
