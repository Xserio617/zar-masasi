fn main() {
    // Without this a changed icon keeps its old picture in the program.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}
