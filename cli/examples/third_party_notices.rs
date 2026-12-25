//! Collect the licenses shipped with the CLI's dependencies for a native release.
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

#[derive(Deserialize)]
struct Metadata {
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    license: Option<String>,
    license_file: Option<PathBuf>,
    source: Option<String>,
    manifest_path: Option<PathBuf>,
}

fn command(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program).args(args).output()?;
    ensure!(
        output.status.success(),
        "{program} failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    Ok(String::from_utf8(output.stdout)?)
}

fn append_package(text: &mut String, package: &Package, root: &Path) -> Result<()> {
    writeln!(
        text,
        "\n{}\n{} {}",
        "=".repeat(72),
        package.name,
        package.version
    )?;
    if let Some(license) = &package.license {
        writeln!(text, "{license}")?;
    }
    let mut files = Vec::new();
    for entry in fs::read_dir(root)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        let stem = name.split(['.', '-', '_']).next().unwrap_or_default();
        if matches!(
            stem,
            "license" | "licence" | "notice" | "copyright" | "copying" | "unlicense"
        ) && entry.file_type()?.is_file()
        {
            files.push(entry.path());
        }
    }
    if let Some(path) = &package.license_file {
        files.push(root.join(path));
    }
    files.sort();
    files.dedup();
    if files.is_empty() {
        eprintln!(
            "No standalone license file for {} {}",
            package.name, package.version
        );
    }
    for file in files {
        let contents =
            fs::read_to_string(&file).with_context(|| format!("Reading {}", file.display()))?;
        writeln!(text, "\n{}", contents.trim())?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let rustc = command("rustc", &["-vV"])?;
    let host = rustc
        .lines()
        .find_map(|line| line.strip_prefix("host: "))
        .context("Missing Rust host")?;
    let metadata: Metadata = serde_json::from_str(&command(
        "cargo",
        &[
            "metadata",
            "--locked",
            "--format-version",
            "1",
            "--filter-platform",
            host,
        ],
    )?)?;
    let mut text = format!("Luna third-party notices\nBuild target: {host}\n");
    for name in ["@linwooddev/style", "@fontsource-variable/inter"] {
        let root = Path::new("cli/node_modules").join(name);
        let package = serde_json::from_slice(&fs::read(root.join("package.json"))?)?;
        append_package(&mut text, &package, &root)?;
    }
    for package in metadata.packages.iter().filter(|pkg| pkg.source.is_some()) {
        let root = package
            .manifest_path
            .as_deref()
            .and_then(Path::parent)
            .context("Missing crate directory")?;
        append_package(&mut text, package, root)?;
    }
    fs::create_dir_all("target")?;
    fs::write("target/THIRD-PARTY-NOTICES.txt", text)?;
    Ok(())
}
