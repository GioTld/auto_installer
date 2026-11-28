use std::fs;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=.env");

    if !Path::new(".env").exists() {
        return;
    }

    let content = fs::read_to_string(".env").expect("No se pudo leer .env");
    for line in content.lines() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = line.split_once('=') {
            println!("cargo:rustc-env={}={}", key.trim(), value.trim());
        }
    }
}
