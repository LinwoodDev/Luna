use std::{fs::File, io::Write};

use anyhow::Context;
use luna_api::models::{
    RepositoryInfo, Resource,
    asset::{Asset, Author},
    validation::{ValidationErrors, validate_resource},
};

use crate::{CreateAssetArgs, CreateAuthorArgs, CreateCommands, CreateRepositoryArgs};

#[derive(rust_embed::RustEmbed)]
#[folder = "../starter"]
#[include = "README.md"]
#[include = "CONTRIBUTING.md"]
#[include = ".gitattributes"]
#[include = ".gitignore"]
#[include = ".github/**"]
#[include = "content/**"]
struct Starter;

pub fn create_repository(args: &CreateRepositoryArgs) -> anyhow::Result<()> {
    let repository_path = std::path::Path::new(&args.path);
    let directory_name = repository_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("my-repository");
    let repository = RepositoryInfo {
        name: args
            .name
            .clone()
            .unwrap_or_else(|| directory_name.to_string()),
        description: args.description.clone(),
        ..Default::default()
    };
    let toml = toml::to_string(&repository)?;
    std::fs::create_dir_all(repository_path)
        .with_context(|| format!("Failed to create parent directories for {}", args.path))?;
    let file_path = repository_path.join("config.toml");
    if file_path.exists() && !args.force {
        return Err(anyhow::anyhow!(
            "Repository configuration file already exists at {}. Use --force to overwrite.",
            file_path.display()
        ));
    }
    let mut file = File::create(file_path).with_context(|| {
        format!(
            "Failed to create repository configuration file at {}",
            args.path
        )
    })?;
    file.write_all(toml.as_bytes())?;
    for path in Starter::iter() {
        let target = repository_path.join(path.as_ref());
        // Preserve existing project files, including when --force replaces config.toml.
        if target.exists() {
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content = Starter::get(path.as_ref()).context("Missing starter file")?;
        std::fs::write(&target, content.data.as_ref())?;
    }
    println!(
        "Repository configuration file created at {}",
        repository_path.display()
    );
    println!("Read README.md, then run luna_cli check and luna_cli build --bundle all.");
    Ok(())
}

pub fn create_author(args: &CreateAuthorArgs) -> anyhow::Result<()> {
    let avatar = args.avatar_url.as_ref().map(|url| Resource {
        url: url.clone(),
        sha256: args.avatar_sha256.clone(),
    });
    let mut errors = Vec::new();
    validate_resource("avatar", avatar.as_ref(), &mut errors);
    if !errors.is_empty() {
        return Err(ValidationErrors::new(errors).into());
    }
    let author = Author {
        name: args.name.clone(),
        display_name: args.display_name.clone(),
        avatar,
        description: args.description.clone(),
        email: args.email.clone(),
        links: args.links.clone(),
    };
    let toml = toml::to_string(&author)?;
    let author_path = std::path::Path::new(&args.path)
        .join("content")
        .join(&args.name);
    std::fs::create_dir_all(&author_path).with_context(|| {
        format!(
            "Failed to create directories for author at {}",
            author_path.display()
        )
    })?;
    let file_path = author_path.join("config.toml");
    if file_path.exists() && !args.force {
        return Err(anyhow::anyhow!(
            "Author file already exists at {}. Use --force to overwrite.",
            file_path.display()
        ));
    }
    let mut file = File::create(file_path)
        .with_context(|| format!("Failed to create author file at {}", author_path.display()))?;
    file.write_all(toml.as_bytes())?;
    println!("Author file created at {}", author_path.display());

    Ok(())
}

pub fn create_asset(args: &CreateAssetArgs) -> anyhow::Result<()> {
    let (download_url, sha256) = if let Some(file) = &args.file {
        anyhow::ensure!(
            !file.is_absolute()
                && !file
                    .components()
                    .any(|part| matches!(part, std::path::Component::ParentDir)),
            "--file must be a relative path inside the repository"
        );
        let source = std::path::Path::new(&args.path).join(file);
        let hash = crate::docs::calculate_sha256(&source)
            .with_context(|| format!("Could not hash {}", source.display()))?;
        let relative = file.to_string_lossy().replace('\\', "/");
        (format!("./{}", relative.trim_start_matches("./")), hash)
    } else {
        (
            args.download_url.clone().unwrap_or_default(),
            args.sha256.clone().unwrap_or_default(),
        )
    };
    let asset = Asset {
        author: args.author.clone(),
        name: args.name.clone(),
        id: format!("{}/{}", args.author, args.name),
        display_name: args.display_name.clone(),
        license: args.license.clone(),
        description: args.description.clone(),
        current_version: luna_api::models::asset::Version {
            name: args.version_name.clone(),
            changes: "Initial release".to_string(),
            download_url,
            sha256,
            ..Default::default()
        },
        ..Default::default()
    };
    let toml = toml::to_string(&asset)?;
    let author_path = std::path::Path::new(&args.path)
        .join("content")
        .join(&args.author);
    if !author_path.exists() {
        return Err(anyhow::anyhow!(
            "Author directory does not exist at {}",
            author_path.display()
        ));
    }
    let asset_path = author_path.join("assets").join(&args.name);
    std::fs::create_dir_all(&asset_path).with_context(|| {
        format!(
            "Failed to create directories for asset at {}",
            asset_path.display()
        )
    })?;
    let file_path = asset_path.join("config.toml");
    if file_path.exists() && !args.force {
        return Err(anyhow::anyhow!(
            "Asset file already exists at {}. Use --force to overwrite.",
            file_path.display()
        ));
    }
    let mut file = File::create(file_path)
        .with_context(|| format!("Failed to create asset file at {}", asset_path.display()))?;
    file.write_all(toml.as_bytes())?;
    println!("Asset file created at {}", asset_path.display());
    if args.file.is_none() && args.download_url.is_none() {
        println!(
            "Set current_version.download_url and current_version.sha256 in config.toml before running luna_cli check."
        );
    }
    Ok(())
}

pub fn create(create_command: &CreateCommands) -> anyhow::Result<()> {
    match create_command {
        CreateCommands::Repository(args) => create_repository(args),
        CreateCommands::Author(args) => create_author(args),
        CreateCommands::Asset(args) => create_asset(args),
    }
}
