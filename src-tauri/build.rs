fn main() {
    println!("cargo:rerun-if-changed=generated/stage-bridge.js");
    tauri_build::build();
}
