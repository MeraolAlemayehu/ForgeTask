fn main() {
    // Re-run (and re-embed the SQL) whenever a migration changes.
    println!("cargo:rerun-if-changed=migrations");
    tauri_build::build()
}
