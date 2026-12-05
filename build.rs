fn main() {
    // rust-i18n reads the locale files inside a proc macro, which cargo doesn't track:
    // without this, editing a translation does not trigger a rebuild.
    println!("cargo:rerun-if-changed=src/locales");
}
