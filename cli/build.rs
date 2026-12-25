use std::env;
use std::fs;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let project_root = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?); // Use CARGO_MANIFEST_DIR

    let source_path = project_root.join("node_modules/@linwooddev/style/css/main.css");
    let destination_path = project_root.join("assets/public/main.css");

    fs::create_dir_all(destination_path.parent().unwrap())?;
    let license_path = project_root.join("node_modules/@linwooddev/style/LICENSE");
    println!("cargo:rerun-if-changed={}", license_path.display());
    let mut css = format!("/*!\n{}\n*/\n", fs::read_to_string(license_path)?).into_bytes();
    css.extend(fs::read(&source_path)?);
    if fs::read(&destination_path).ok().as_deref() != Some(css.as_slice()) {
        fs::write(&destination_path, css)?;
    }

    println!("cargo:rerun-if-changed={}", source_path.display());
    println!("cargo:rerun-if-changed=assets");
    println!("cargo:rerun-if-changed=../starter");

    Ok(())
}
