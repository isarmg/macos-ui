use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let fonts_dir = manifest_dir.join("..").join("..").join("assets").join("fonts");
    println!("cargo:rerun-if-changed={}", fonts_dir.display());

    let mut font_paths: Vec<PathBuf> = Vec::new();
    if let Ok(entries) = fs::read_dir(&fonts_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file()
                && let Some(ext) = path.extension().and_then(|e| e.to_str())
                && matches!(ext.to_ascii_lowercase().as_str(), "otf" | "ttf" | "ttc")
            {
                println!("cargo:rerun-if-changed={}", path.display());
                font_paths.push(path);
            }
        }
    }
    font_paths.sort();

    let out_dir = PathBuf::from(env::var("OUT_DIR").unwrap());
    let dest = out_dir.join("embedded_fonts.rs");

    let mut code = String::from(
        "pub fn embedded_apple_fonts() -> Vec<std::borrow::Cow<'static, [u8]>> {\n    vec![\n",
    );
    for path in font_paths {
        let canonical = fs::canonicalize(&path).unwrap_or(path);
        code.push_str(&format!(
            "        std::borrow::Cow::Borrowed(include_bytes!({:?})),\n",
            canonical.to_string_lossy()
        ));
    }
    code.push_str("    ]\n}\n");

    fs::write(&dest, code).expect("failed to write embedded_fonts.rs");
}
