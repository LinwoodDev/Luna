mod create;
mod directory;
mod docs;
mod generator;

use anyhow::{Context, Result};
use clap::{Args, Parser, Subcommand};
use luna_api::models::{RepositoryData, schema};
use std::fs::File;
use std::io::Write;

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Inspect the generated index file
    Index {
        #[command(flatten)]
        args: InspectArgs,
        /// The path of the index file.
        #[arg(default_value = "output/index-v1.json")]
        path: String,
    },
    /// Create new files
    #[command(subcommand)]
    Create(CreateCommands),
    /// Create a starter registry with an example asset, guides, and GitHub workflows
    Init(CreateRepositoryArgs),
    /// Inspect the current repository
    Get(InspectArgs),
    /// Validate the current repository
    #[command(visible_alias = "validate")]
    Check(RepositoryPathArgs),
    /// Print or write the Luna index JSON Schema
    Schema {
        /// Optional output path. Prints to stdout when omitted.
        path: Option<String>,
    },
    /// Generate an index file out of the current repository
    Generate {
        /// The path where the index file should get generated.
        #[arg(default_value = "output/index-v1.json")]
        path: String,
    },
    /// Generate documentation for the current index file
    Docs(DocsArgs),
    /// Generate an index file and documentation
    Build(DocsArgs),
    /// Build a fresh temporary preview or serve an existing site
    Preview(PreviewArgs),
}

#[derive(Subcommand)]
enum CreateCommands {
    /// Create a starter registry with configuration, content, and contribution files
    Repository(CreateRepositoryArgs),
    /// Create a new author file (content/{author}/config.toml)
    Author(CreateAuthorArgs),
    /// Create a new asset file (content/{author}/assets/{name}/config.toml)
    Asset(CreateAssetArgs),
}

#[derive(Args)]
struct CreateRepositoryArgs {
    /// The name of the repository. Defaults to the name of the created directory.
    #[arg(short, long)]
    name: Option<String>,
    /// The description of the repository.
    #[arg(short, long)]
    description: Option<String>,
    /// The path of the repository
    #[arg(short, long, default_value = ".")]
    path: String,
    /// Overwrite config.toml if it exists. Other existing project files are preserved.
    #[arg(short, long)]
    force: bool,
}

#[derive(Args)]
struct CreateAuthorArgs {
    /// The name of the author.
    #[arg()]
    name: String,
    /// The display name of the author.
    #[arg(short = 'n', long)]
    display_name: Option<String>,
    /// Avatar URL or local path relative to the registry root.
    #[arg(short, long)]
    avatar_url: Option<String>,
    /// SHA-256 of the avatar. Required for HTTP(S) URLs.
    #[arg(long, requires = "avatar_url")]
    avatar_sha256: Option<String>,
    /// The description of the author.
    #[arg(short, long)]
    description: Option<String>,
    /// The email of the author.
    #[arg(short, long)]
    email: Option<String>,
    /// Links related to the author.
    #[arg(short, long)]
    links: Vec<String>,
    /// The path of the repository
    #[arg(short, long, default_value = ".")]
    path: String,
    /// Overwrite the file if it already exists.
    #[arg(short, long)]
    force: bool,
}

#[derive(Args)]
struct CreateAssetArgs {
    /// The name of the author.
    #[arg()]
    author: String,
    /// The name of the asset.
    #[arg()]
    name: String,
    /// Human-readable title shown in the library.
    #[arg(long)]
    display_name: Option<String>,
    /// License for this asset, for example CC-BY-4.0.
    #[arg(long)]
    license: Option<String>,
    /// The description of the asset.
    #[arg(short, long)]
    description: Option<String>,
    /// Local file inside the repository. Calculates SHA-256 automatically.
    #[arg(long, conflicts_with_all = ["download_url", "sha256"])]
    file: Option<std::path::PathBuf>,
    /// Download URL for a remotely hosted file. Requires --sha256.
    #[arg(long, requires = "sha256")]
    download_url: Option<String>,
    /// SHA-256 of the remote download. Requires --download-url.
    #[arg(long, requires = "download_url")]
    sha256: Option<String>,
    /// Version of the new asset.
    #[arg(long, default_value = "1.0.0")]
    version_name: String,
    /// The path of the repository
    #[arg(short, long, default_value = ".")]
    path: String,
    /// Overwrite the file if it already exists.
    #[arg(short, long)]
    force: bool,
}

#[derive(Args)]
struct RepositoryPathArgs {
    /// The path of the repository
    #[arg(short, long, default_value = ".")]
    path: String,
}

#[derive(Args)]
struct PreviewArgs {
    /// Serve this directory as-is instead of rebuilding the current registry.
    path: Option<std::path::PathBuf>,
    /// Files to bundle in the temporary preview.
    #[arg(long, value_enum, default_value_t = docs::BundleStrategy::All, conflicts_with = "path")]
    bundle: docs::BundleStrategy,
    /// Optional template and public file overrides for the temporary preview.
    #[arg(long, conflicts_with = "path")]
    custom_root: Option<String>,
    /// The port to serve on.
    #[arg(short, long, default_value_t = 8000)]
    port: u16,
    /// IP address to listen on. Use 0.0.0.0 to share on your network.
    #[arg(long, default_value = "127.0.0.1")]
    host: std::net::IpAddr,
}

#[derive(Args, Clone)]
struct InspectArgs {
    #[command(subcommand)]
    command: InspectCommands,
}

#[derive(Subcommand, Clone)]
enum InspectCommands {
    Author {
        name: String,
    },
    Authors,
    /// Look up author/name or a unique short name
    Asset {
        name: String,
    },
    Assets,
}

#[derive(Args)]
struct DocsArgs {
    /// The path where the docs should get generated.
    #[arg(default_value = "output/docs")]
    path: String,
    /// The path of the index file.
    #[arg(default_value = "output/index-v1.json")]
    index: String,
    /// The page size of lists. Default to: 20
    #[arg(long, default_value_t = 20)]
    page_size: usize,
    /// The strategy for bundling assets.
    #[arg(long, default_value_t = docs::BundleStrategy::Auto, value_enum)]
    bundle: docs::BundleStrategy,
    /// Optional root directory for custom docs templates and static files.
    ///
    /// Expected structure:
    /// - templates/**/*.hbs
    /// - components/**/*.hbs
    /// - layouts/**/*.hbs
    /// - public/**/*
    #[arg(long)]
    custom_root: Option<String>,
    /// URL path of the published site, such as /my-registry/ for GitHub Pages.
    #[arg(long, default_value = "/")]
    base_path: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // You can check for the existence of subcommands, and if found use their
    // matches just as you would the top level cmd
    match &cli.command {
        Commands::Create(create_command) => create::create(create_command)?,
        Commands::Init(args) => create::create_repository(args)?,
        Commands::Check(args) => check(args.path.to_owned())?,
        Commands::Schema { path } => {
            let schema = schema::index_schema_pretty()?;
            if let Some(path) = path {
                let path = std::path::PathBuf::from(path);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent).context("Could not create schema directory")?;
                }
                std::fs::write(&path, schema).context("Could not write schema file")?;
                println!("Successfully generated schema file at {path:?}.");
            } else {
                println!("{schema}");
            }
        }
        Commands::Generate { path } => generate(path.to_owned())?,
        Commands::Docs(args) => docs(
            args.path.to_owned(),
            args.index.to_owned(),
            args.page_size,
            args.bundle.clone(),
            args.custom_root.to_owned(),
            args.base_path.to_owned(),
        )?,
        Commands::Build(args) => {
            generate(args.index.to_owned())?;
            docs(
                args.path.to_owned(),
                args.index.to_owned(),
                args.page_size,
                args.bundle.clone(),
                args.custom_root.to_owned(),
                args.base_path.to_owned(),
            )?;
        }
        Commands::Preview(args) => preview(args)?,
        Commands::Index { args, path } => {
            let index_content = std::fs::read_to_string(path)
                .with_context(|| format!("Could not read index file {path}"))?;

            let data =
                RepositoryData::from_index(&index_content).context("Could not parse index file")?;

            inspect(&data, args)?;
        }
        Commands::Get(args) => {
            let directory = directory::RepositoryDirectory::default();
            let data = directory
                .generate_index()
                .context("Error while generating index")?;

            inspect(&data, args)?;
        }
    }
    Ok(())
}

fn inspect(data: &RepositoryData, args: &InspectArgs) -> Result<()> {
    match &args.command {
        InspectCommands::Author { name } => {
            let author = data
                .authors
                .iter()
                .find(|a| a.name == *name)
                .with_context(|| format!("Author not found: {name}"))?;
            println!("{author:#?}");
        }
        InspectCommands::Authors => {
            for author in &data.authors {
                println!("{}", author.name);
            }
        }
        InspectCommands::Asset { name } => {
            let mut matches = data
                .assets
                .iter()
                .filter(|a| a.id == *name || a.name == *name);
            let asset = matches
                .next()
                .with_context(|| format!("Asset not found: {name}"))?;
            anyhow::ensure!(
                matches.next().is_none(),
                "Ambiguous asset name '{name}'. Use author/name."
            );
            println!("{asset:#?}");
        }
        InspectCommands::Assets => {
            for asset in &data.assets {
                println!("{}", asset.id);
            }
        }
    }
    Ok(())
}

fn docs(
    path: String,
    index: String,
    page_size: usize,
    bundle: docs::BundleStrategy,
    custom_root: Option<String>,
    base_path: String,
) -> Result<()> {
    let index_content = std::fs::read_to_string(&index)
        .with_context(|| format!("Could not read index file {index}"))?;

    let data = RepositoryData::from_index(&index_content).context("Could not parse index file")?;
    data.validate().context("Index validation failed")?;

    docs::generate_docs(&data, path, page_size, bundle, custom_root, &base_path)
        .context("Error while generating docs")?;

    println!("Successfully generated docs.");
    Ok(())
}

fn generate(path: String) -> Result<()> {
    let path = std::path::PathBuf::from(path);
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).context("Could not create directory")?;
    }

    let data = current_registry()?;
    let mut file = File::create(&path).context("Cannot create file")?;
    let json = data.to_index().context("Could not generate json")?;
    file.write_all(json.as_ref())
        .context("Could not write file")?;

    println!("Successfully generated index file at {path:?}.");
    Ok(())
}

fn check(path: String) -> Result<()> {
    let directory = directory::RepositoryDirectory::new(Some(&path));
    let data = directory
        .generate_index()
        .context("Error while generating index")?;
    data.validate().context("Repository validation failed")?;
    println!(
        "Repository is valid: {} author(s), {} asset(s).",
        data.authors.len(),
        data.assets.len()
    );
    Ok(())
}

fn current_registry() -> Result<RepositoryData> {
    let directory = directory::RepositoryDirectory::default();
    let data = directory
        .generate_index()
        .context("Error while generating index")?;
    data.validate().context("Repository validation failed")?;

    Ok(data)
}

fn preview(args: &PreviewArgs) -> Result<()> {
    use axum::http::{HeaderValue, header::CACHE_CONTROL};

    // Keep the temporary directory alive until the server shuts down.
    let site;
    let path = if let Some(path) = args.path.clone() {
        path
    } else {
        let data = current_registry()?;
        site = tempfile::tempdir()?;
        let output = site.path().to_str().context("Invalid temporary path")?;
        docs::generate_docs(
            &data,
            output.to_owned(),
            20,
            args.bundle.clone(),
            args.custom_root.clone(),
            "/",
        )
        .context("Could not build preview")?;
        site.path().to_owned()
    };
    let rt = tokio::runtime::Runtime::new()?;
    rt.block_on(async {
        let app = axum::Router::new()
            .fallback_service(tower_http::services::ServeDir::new(path))
            .layer(axum::middleware::map_response(
                |mut response: axum::response::Response| async move {
                    response
                        .headers_mut()
                        .insert(CACHE_CONTROL, HeaderValue::from_static("no-cache"));
                    response
                },
            ));
        let addr = std::net::SocketAddr::new(args.host, args.port);
        let listener = tokio::net::TcpListener::bind(addr).await?;
        println!("Listening on http://{}", listener.local_addr()?);
        axum::serve(listener, app)
            .with_graceful_shutdown(async {
                let _ = tokio::signal::ctrl_c().await;
            })
            .await?;
        Ok(())
    })
}
