use clap::ValueEnum;
use digest_io::IoWrapper;
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use handlebars::handlebars_helper;
use luna_api::models::{RepositoryData, Resource, asset::Version, is_remote};
use luna_generator::{route::LunaRouter, template::handlebars::HandlebarsTemplateEngine};
use rust_embed::RustEmbed;
use serde_json::{Map, Value, json};
use thiserror::Error;

#[derive(Error, Debug)]
pub enum DocsError {
    #[error("Template invalid: {0}")]
    Template(Box<dyn std::error::Error + Send + Sync>),
    #[error("Render {0} failed: {1}")]
    Render(String, Box<dyn std::error::Error + Send + Sync>),
    #[error("IO failed: {0}")]
    Io(#[from] std::io::Error),
    #[error("Download failed: {0}")]
    Download(#[from] reqwest::Error),
    #[error("Checksum mismatch on {path}: expected {expected}, found {actual}")]
    ChecksumMismatch {
        path: String,
        expected: String,
        actual: String,
    },
    #[error("Page size must be greater than zero")]
    InvalidPageSize,
    #[error(
        "Base path must start and end with / and contain no whitespace, query, fragment, or parent segments"
    )]
    InvalidBasePath,
    #[error("Index serialization failed: {0}")]
    Serialize(#[from] serde_json::Error),
}

#[derive(ValueEnum, Clone, Debug, Default, PartialEq)]
pub enum BundleStrategy {
    /// Leave every URL unchanged.
    None,
    /// Bundle only images.
    Images,
    /// Bundle images and local downloads, preserving remote download URLs.
    #[default]
    Auto,
    /// Bundle images and verify every download, including remote files.
    All,
}

#[derive(RustEmbed)]
#[folder = "assets"]
#[exclude = "public/*"]
struct Templates;
#[derive(RustEmbed)]
#[folder = "assets/public"]
struct Public;

#[derive(RustEmbed)]
#[folder = "node_modules/@fontsource-variable/inter"]
#[include = "index.css"]
#[include = "files/*-wght-normal.woff2"]
#[include = "LICENSE"]
struct Inter;

fn build_engine() -> Result<HandlebarsTemplateEngine<'static>, DocsError> {
    let mut engine = HandlebarsTemplateEngine::new();
    handlebars_helper!(markdown_helper: |value: Value| {
        let content = value.as_str().unwrap_or("");
        markdown::to_html_with_options(content, &markdown::Options::gfm()).unwrap_or(content.to_string())
    });
    engine
        .registry()
        .register_helper("md", Box::new(markdown_helper));
    handlebars_helper!(inc: |x: i64| x + 1);
    handlebars_helper!(dec: |x: i64| x - 1);
    handlebars_helper!(sub: |a: i64, b: i64| a - b);
    handlebars_helper!(concat: |*args| {
        args.iter()
            .map(|v| v.as_str().unwrap_or(""))
            .collect::<Vec<&str>>()
            .join("")
    });
    // First check display Some<String> and then name
    handlebars_helper!(display: |named: Value| {
        let v = named
            .get("display_name")
            .filter(|value| value.as_str().is_some_and(|name| !name.is_empty()))
            .or_else(|| named.get("name"))
            .unwrap_or(&named);
        match v {
            Value::String(s) => s.clone(),
            other            => other.to_string(),
        }
    });
    handlebars_helper!(initial: |title: str| title.trim().chars().next().unwrap_or('?').to_string());
    engine
        .registry()
        .register_helper("initial", Box::new(initial));
    // Use the same ID-based hue as search.js, including for non-ASCII names.
    handlebars_helper!(hue: |id: str| id.bytes().fold(0u32, |h, byte| (31*h + u32::from(byte)) % 360));
    engine.registry().register_helper("hue", Box::new(hue));
    handlebars_helper!(link_host: |url: str| {
        reqwest::Url::parse(url).ok()
            .and_then(|parsed| parsed.host_str().map(str::to_owned))
            .unwrap_or_else(|| url.to_owned())
    });
    engine
        .registry()
        .register_helper("link_host", Box::new(link_host));
    handlebars_helper!(query_value: |value: str| {
        form_urlencoded::byte_serialize(value.as_bytes()).collect::<String>()
    });
    engine
        .registry()
        .register_helper("query_value", Box::new(query_value));
    // slug helper for building category URLs
    handlebars_helper!(slug: |s: str| {
        slugify(s)
    });
    engine
        .registry()
        .register_helper("display", Box::new(display));
    engine
        .registry()
        .register_helper("concat", Box::new(concat));
    engine.registry().register_helper("inc", Box::new(inc));
    engine.registry().register_helper("dec", Box::new(dec));
    engine.registry().register_helper("sub", Box::new(sub));
    engine.registry().register_helper("slug", Box::new(slug));
    register_embed_templates(&mut engine)?;
    Ok(engine)
}

fn register_embed_templates(
    engine: &mut HandlebarsTemplateEngine<'static>,
) -> Result<(), DocsError> {
    for file in Templates::iter() {
        let path = file.as_ref();
        let content = Templates::get(path).unwrap();
        let content =
            std::str::from_utf8(&content.data).map_err(|e| DocsError::Template(Box::new(e)))?;
        engine
            .registry()
            .register_template_string(path, content)
            .map_err(|e| DocsError::Template(Box::new(e)))?;
    }

    Ok(())
}

fn register_custom_templates(
    engine: &mut HandlebarsTemplateEngine<'static>,
    custom_root: Option<&Path>,
) -> Result<(), DocsError> {
    let Some(custom_root) = custom_root else {
        return Ok(());
    };
    if !custom_root.exists() {
        return Ok(());
    }

    for file in collect_files(custom_root)? {
        if file.extension().and_then(|e| e.to_str()) != Some("hbs") {
            continue;
        }
        let rel_path = file
            .strip_prefix(custom_root)
            .map_err(std::io::Error::other)?;
        let template_name = rel_path.to_string_lossy().replace('\\', "/");
        let content = fs::read_to_string(&file)?;
        engine
            .registry()
            .register_template_string(&template_name, content)
            .map_err(|e| DocsError::Template(Box::new(e)))?;
    }

    Ok(())
}

fn collect_files(path: &Path) -> Result<Vec<PathBuf>, DocsError> {
    let mut files = Vec::new();
    if !path.exists() {
        return Ok(files);
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let entry_path = entry.path();
        if entry_path.is_dir() {
            files.extend(collect_files(&entry_path)?);
        } else {
            files.push(entry_path);
        }
    }
    Ok(files)
}

fn bundle_assets(
    data: &mut RepositoryData,
    output: &Path,
    cache: &Path,
    strategy: &BundleStrategy,
) -> Result<(), DocsError> {
    let bundle_image = |image: &mut Resource, stem: &str| -> Result<(), DocsError> {
        let path = format!("assets/images/{stem}.{}", get_extension(&image.url));
        image.url = download_asset(&image.url, output, cache, &path, image.sha256.as_deref())?;
        Ok(())
    };
    if let Some(logo) = &mut data.info.logo {
        bundle_image(logo, "logo")?;
    }
    for (id, collection) in &mut data.info.collections {
        if let Some(icon) = &mut collection.icon {
            bundle_image(icon, &format!("collections/{id}"))?;
        }
    }
    for author in &mut data.authors {
        if let Some(avatar) = &mut author.avatar {
            bundle_image(avatar, &format!("authors/{}", author.name))?;
        }
    }
    for asset in &mut data.assets {
        if let Some(thumbnail) = &mut asset.thumbnail {
            bundle_image(thumbnail, &format!("assets/{}_thumbnail", asset.id))?;
        }
        if let Some(previews) = &mut asset.previews {
            for (i, preview) in previews.iter_mut().enumerate() {
                bundle_image(preview, &format!("assets/{}_preview_{i}", asset.id))?;
            }
        }

        if matches!(strategy, BundleStrategy::All | BundleStrategy::Auto) {
            // Bundle Versions
            for version in std::iter::once(&mut asset.current_version)
                .chain(asset.previous_versions.iter_mut())
            {
                if *strategy == BundleStrategy::Auto && is_remote(&version.download_url) {
                    continue;
                }
                let filename = url_filename(&version.download_url)
                    .unwrap_or_else(|| format!("{}.zip", version.name));
                let rel_path = format!(
                    "assets/downloads/{}/{}/{}",
                    asset.id, version.name, filename
                );
                version.download_url = download_asset(
                    &version.download_url,
                    output,
                    cache,
                    &rel_path,
                    Some(&version.sha256),
                )?;
            }
        }
    }
    Ok(())
}

fn download_asset(
    url: &str,
    output_root: &Path,
    cache: &Path,
    rel_path: &str,
    expected_sha256: Option<&str>,
) -> Result<String, DocsError> {
    if !Path::new(rel_path)
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
    {
        return Err(std::io::Error::other(format!("Invalid bundled file path: {rel_path}")).into());
    }
    let target_path = output_root.join(rel_path);
    let cached = cache.join(rel_path);
    if let Some(parent) = target_path.parent() {
        fs::create_dir_all(parent)?;
    }

    if !is_remote(url) {
        fs::copy(url, &target_path)?;
    } else if let Some(expected) = expected_sha256
        && calculate_sha256(&cached).is_ok_and(|actual| actual.eq_ignore_ascii_case(expected))
    {
        fs::copy(&cached, &target_path)?;
    } else {
        let response = reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(60))
            .build()?
            .get(url)
            .send()?
            .error_for_status()?;
        let content = response.bytes()?;
        let mut file = fs::File::create(&target_path)?;
        file.write_all(&content)?;
    }

    // Verify after download if checksum provided
    if let Some(expected) = expected_sha256 {
        let actual = calculate_sha256(&target_path)?;
        if !actual.eq_ignore_ascii_case(expected) {
            return Err(DocsError::ChecksumMismatch {
                path: rel_path.to_string(),
                expected: expected.to_string(),
                actual,
            });
        }
    }

    Ok(format!("./{rel_path}"))
}

pub(crate) fn calculate_sha256(path: &Path) -> Result<String, DocsError> {
    let mut file = fs::File::open(path)?;
    let mut hasher = IoWrapper(Sha256::new());
    std::io::copy(&mut file, &mut hasher)?;
    Ok(hex::encode(hasher.0.finalize()))
}

fn url_filename(url: &str) -> Option<String> {
    let url = url.split('?').next().unwrap_or(url);
    Path::new(url)
        .file_name()
        .map(|f| f.to_string_lossy().to_string())
}

fn get_extension(url: &str) -> String {
    let url = url.split('?').next().unwrap_or(url);
    Path::new(url)
        .extension()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "png".to_string())
}

// Simple slugify for route paths
fn slugify<S: AsRef<str>>(s: S) -> String {
    let s = s.as_ref().to_lowercase();
    let mut out = String::new();
    let mut prev_dash = false;
    for ch in s.chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
            prev_dash = false;
        } else if !prev_dash {
            out.push('-');
            prev_dash = true;
        }
    }
    out.trim_matches('-').to_string()
}

fn pages<T>(items: &[T], page_size: usize) -> Vec<&[T]> {
    if items.is_empty() {
        vec![&[]]
    } else {
        items.chunks(page_size).collect()
    }
}

fn pagination_paths(
    base: &str,
    index: usize,
    page_count: usize,
) -> (String, Option<String>, Option<String>) {
    let current = if index == 0 {
        format!("{base}.html")
    } else {
        format!("{base}/{}.html", index + 1)
    };
    let previous = (index > 0).then(|| {
        if index == 1 {
            format!("{base}.html")
        } else {
            format!("{base}/{index}.html")
        }
    });
    let next = (index + 1 < page_count).then(|| format!("{base}/{}.html", index + 2));
    (current, previous, next)
}

struct PaginationContext {
    index: usize,
    page_count: usize,
    page_size: usize,
    page_len: usize,
    total_count: usize,
    previous: Option<String>,
    next: Option<String>,
}

fn add_pagination_context(context: &mut Map<String, Value>, pagination: PaginationContext) {
    context.insert("current_page".to_string(), json!(pagination.index + 1));
    context.insert("last_page".to_string(), json!(pagination.page_count));
    context.insert("previous_page_path".to_string(), json!(pagination.previous));
    context.insert("next_page_path".to_string(), json!(pagination.next));
    context.insert("total_count".to_string(), json!(pagination.total_count));
    context.insert(
        "page_start".to_string(),
        json!((pagination.page_len > 0).then_some(pagination.index * pagination.page_size + 1)),
    );
    context.insert(
        "page_end".to_string(),
        json!(
            (pagination.page_len > 0)
                .then_some(pagination.index * pagination.page_size + pagination.page_len)
        ),
    );
}

pub fn generate_docs(
    data: &RepositoryData,
    output: String,
    page_size: usize,
    bundle: BundleStrategy,
    custom_root: Option<String>,
    base_path: &str,
) -> Result<(), DocsError> {
    if page_size == 0 {
        return Err(DocsError::InvalidPageSize);
    }
    if !base_path.starts_with('/')
        || !base_path.ends_with('/')
        || base_path
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '?' | '#' | '\\'))
        || base_path.contains("//")
        || base_path.split('/').any(|part| matches!(part, "." | ".."))
    {
        return Err(DocsError::InvalidBasePath);
    }

    let destination = Path::new(&output);
    fs::create_dir_all(destination)?;
    let staging = tempfile::Builder::new()
        .prefix(".luna-build-")
        .tempdir_in(destination)?;
    let output_path = staging.path();

    let mut data = data.clone();

    if bundle != BundleStrategy::None {
        bundle_assets(&mut data, output_path, destination, &bundle)?;
    }

    let mut router = LunaRouter::new();
    let root = base_path.to_string();
    let custom_root = custom_root.map(PathBuf::from);
    let mut engine = build_engine()?;
    register_custom_templates(&mut engine, custom_root.as_deref())?;

    #[derive(serde::Serialize)]
    struct PageContext<'a> {
        #[serde(flatten)]
        data: &'a Value,
        route_path: &'a str,
    }

    let add_route = |router: &mut LunaRouter,
                     path: &str,
                     template: &str,
                     context: &Value|
     -> Result<(), DocsError> {
        let route_path = match path {
            "index.html" => "./",
            _ if path.ends_with("/index.html") => path.trim_end_matches("index.html"),
            _ => path,
        };
        let page = PageContext {
            data: context,
            route_path,
        };
        router
            .add_context_route(path, &engine, template, &page)
            .map_err(|e| DocsError::Render(path.to_string(), e))
    };
    router.add_simple_route("index-v1.json", data.to_index()?);
    let mut base_context = Map::new();
    base_context.insert("info".to_string(), json!(data.info));
    base_context.insert("root".to_string(), json!(root));
    base_context.insert(
        "luna".to_string(),
        json!({ "name": env!("CARGO_PKG_NAME"), "version": env!("CARGO_PKG_VERSION") }),
    );

    // Build categories list and summaries
    let all_categories: BTreeSet<_> = data
        .info
        .categories
        .iter()
        .chain(data.assets.iter().flat_map(|asset| &asset.categories))
        .cloned()
        .collect();
    let mut slugs = BTreeMap::new();
    let mut used = BTreeSet::new();
    for name in &all_categories {
        let mut slug = slugify(name);
        if slug.is_empty() || !used.insert(slug.clone()) {
            // A double dash cannot occur in a normal slug.
            slug = format!("category--{}", hex::encode(&Sha256::digest(name)[..12]));
        }
        slugs.insert(name.clone(), slug);
    }
    base_context.insert("category_slugs".into(), json!(slugs));

    let mut categories_summaries: Vec<Map<String, Value>> = Vec::new();
    for name in &all_categories {
        let count = data
            .assets
            .iter()
            .filter(|a| a.categories.contains(name))
            .count();
        let mut m = Map::new();
        m.insert("name".to_string(), Value::String(name.clone()));
        m.insert("slug".to_string(), json!(slugs[name]));
        m.insert("count".to_string(), json!(count));
        categories_summaries.push(m);
    }
    base_context.insert("categories".to_string(), json!(all_categories));
    base_context.insert("asset_count".to_string(), json!(data.assets.len()));
    base_context.insert("author_count".to_string(), json!(data.authors.len()));
    base_context.insert("category_count".to_string(), json!(all_categories.len()));

    let context = &Value::Object(base_context.clone());
    let mut home = base_context.clone();
    home.insert(
        "assets".into(),
        json!(&data.assets[..data.assets.len().min(6)]),
    );
    add_route(
        &mut router,
        "index.html",
        "templates/index.hbs",
        &Value::Object(home),
    )?;
    add_route(&mut router, "search.html", "templates/search.hbs", context)?;

    for (id, collection) in &data.info.collections {
        let mut ctx = base_context.clone();
        ctx.insert("collection".into(), json!(collection));
        ctx.insert("collection_id".into(), json!(id));
        ctx.insert(
            "collection_path".into(),
            json!(format!("collections/{id}.html")),
        );
        let assets: Vec<_> = data
            .assets
            .iter()
            .filter(|asset| asset.collection.as_ref() == Some(id))
            .collect();
        ctx.insert("assets".into(), json!(assets));
        add_route(
            &mut router,
            &format!("collections/{id}.html"),
            "templates/collection.hbs",
            &Value::Object(ctx),
        )?;
    }

    // Categories overview page
    {
        let mut ctx = base_context.clone();
        ctx.insert(
            "categories_summaries".to_string(),
            json!(categories_summaries),
        );
        let v = &Value::Object(ctx);
        add_route(
            &mut router,
            "categories.html",
            "templates/categories.hbs",
            v,
        )?;
    }

    // Per-category pages (paginated)
    for cat in all_categories.iter() {
        let assets_for_cat: Vec<_> = data
            .assets
            .iter()
            .filter(|a| a.categories.contains(cat))
            .collect();
        let chunks = pages(&assets_for_cat, page_size);
        let page_count = chunks.len();
        for (i, chunk) in chunks.into_iter().enumerate() {
            let mut ctx = base_context.clone();
            let slug = &slugs[cat];
            let base = format!("categories/{slug}");
            let (path, previous, next) = pagination_paths(&base, i, page_count);
            ctx.insert("category".to_string(), json!({ "name": cat }));
            ctx.insert("assets".to_string(), json!(chunk));
            add_pagination_context(
                &mut ctx,
                PaginationContext {
                    index: i,
                    page_count,
                    page_size,
                    page_len: chunk.len(),
                    total_count: assets_for_cat.len(),
                    previous,
                    next,
                },
            );
            let v = &Value::Object(ctx);
            add_route(&mut router, &path, "templates/category.hbs", v)?;
        }
    }

    let asset_pages = pages(&data.assets, page_size);
    let page_count = asset_pages.len();
    for (i, assets) in asset_pages.into_iter().enumerate() {
        let mut asset_context = base_context.clone();
        asset_context.insert("assets".to_string(), json!(assets));
        let (path, previous, next) = pagination_paths("assets", i, page_count);
        add_pagination_context(
            &mut asset_context,
            PaginationContext {
                index: i,
                page_count,
                page_size,
                page_len: assets.len(),
                total_count: data.assets.len(),
                previous,
                next,
            },
        );
        let context = &Value::Object(asset_context);
        add_route(&mut router, &path, "templates/assets.hbs", context)?;
    }

    let author_pages = pages(&data.authors, page_size);
    let page_count = author_pages.len();
    for (i, authors) in author_pages.into_iter().enumerate() {
        let mut author_context = base_context.clone();
        author_context.insert("authors".to_string(), json!(authors));
        let (path, previous, next) = pagination_paths("authors", i, page_count);
        add_pagination_context(
            &mut author_context,
            PaginationContext {
                index: i,
                page_count,
                page_size,
                page_len: authors.len(),
                total_count: data.authors.len(),
                previous,
                next,
            },
        );
        let context = &Value::Object(author_context);
        add_route(&mut router, &path, "templates/authors.hbs", context)?;
    }

    for author in data.authors.iter() {
        let mut author_context = base_context.clone();
        author_context.insert("author".to_string(), json!(author));
        author_context.insert(
            "assets".to_string(),
            json!(
                data.assets
                    .iter()
                    .filter(|a| a.author == author.name)
                    .collect::<Vec<_>>()
            ),
        );
        let context = &Value::Object(author_context);
        add_route(
            &mut router,
            &format!("{}/index.html", author.name),
            "templates/author.hbs",
            context,
        )?;
    }

    for asset in data.assets.iter() {
        let mut asset_context = base_context.clone();
        asset_context.insert("asset".to_string(), json!(asset));
        if let Some(id) = &asset.collection
            && let Some(collection) = data.info.collections.get(id)
        {
            asset_context.insert("asset_collection".into(), json!(collection));
            asset_context.insert(
                "collection_path".into(),
                json!(format!("collections/{id}.html")),
            );
        }
        let context = &Value::Object(asset_context.clone());
        let images = asset
            .previews
            .as_ref()
            .filter(|urls| !urls.is_empty())
            .map(|_| "images");
        for page in ["index", "changes"].into_iter().chain(images) {
            add_route(
                &mut router,
                &format!("{}/{}/{}.html", asset.author, asset.name, page),
                &format!("templates/asset/{page}.hbs"),
                context,
            )?;
        }

        let mut build_download_page = |path: &str, version: &Version| -> Result<(), DocsError> {
            let mut version_context = asset_context.clone();
            version_context.insert("version".to_string(), json!(version));
            let v_ctx = &Value::Object(version_context);
            add_route(&mut router, path, "templates/asset/download.hbs", v_ctx)?;
            Ok(())
        };
        build_download_page(
            &format!("{}/{}/download.html", asset.author, asset.name),
            &asset.current_version,
        )?;
        for version in std::iter::once(&asset.current_version).chain(asset.previous_versions.iter())
        {
            build_download_page(
                &format!(
                    "{}/{}/download/{}.html",
                    asset.author, asset.name, version.name
                ),
                version,
            )?;
        }
    }

    copy_public(output_path, custom_root.as_deref())?;
    router.generate(output_path)?;
    publish_site(output_path, destination)?;

    Ok(())
}

// Only retire files previously written by Luna. A registry may also keep a CNAME
// or other host-specific files in the output directory.
fn publish_site(staging: &Path, destination: &Path) -> Result<(), DocsError> {
    const MANIFEST: &str = ".luna-files.json";
    let manifest = destination.join(MANIFEST);
    let previous: BTreeSet<PathBuf> = match fs::read(&manifest) {
        Ok(bytes) => serde_json::from_slice(&bytes)?,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            if destination.join("index-v1.json").is_file()
                && destination.join("navigation.js").is_file()
            {
                return Err(std::io::Error::other("Existing site has no Luna file manifest. Build into a fresh output directory to avoid publishing obsolete files.").into());
            }
            BTreeSet::new()
        }
        Err(e) => return Err(e.into()),
    };
    let current: BTreeSet<_> = collect_files(staging)?
        .into_iter()
        .map(|file| file.strip_prefix(staging).unwrap().to_owned())
        .collect();
    let root = destination.canonicalize()?;
    for path in previous.difference(&current) {
        if !path
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
        {
            continue;
        }
        let file = destination.join(path);
        if file.try_exists()? && file.canonicalize()?.starts_with(&root) {
            fs::remove_file(file)?;
        }
    }
    for path in &current {
        let file = destination.join(path);
        fs::create_dir_all(file.parent().unwrap())?;
        fs::rename(staging.join(path), file)?;
    }
    // Persist forward slashes so builds can move between Windows and Unix.
    let entries: Vec<_> = current
        .iter()
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .collect();
    fs::write(manifest, serde_json::to_vec(&entries)?)?;
    Ok(())
}

fn copy_public(output: &Path, custom_root: Option<&Path>) -> Result<(), DocsError> {
    for file in Inter::iter() {
        let path = output.join("fonts").join(file.as_ref());
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(path, Inter::get(&file).unwrap().data)?;
    }
    for file in Public::iter() {
        let path = file.as_ref();
        let content = Public::get(path).unwrap();
        let path = output.join(path);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut file = fs::File::create(path)?;
        file.write_all(&content.data)?;
    }

    if let Some(custom_root) = custom_root {
        let public_root = custom_root.join("public");
        for file in collect_files(&public_root)? {
            let rel = file
                .strip_prefix(&public_root)
                .map_err(std::io::Error::other)?;
            let target = output.join(rel);
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::copy(file, target)?;
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_collections_still_have_one_page() {
        let items: Vec<String> = Vec::new();

        assert_eq!(pages(&items, 20), vec![&[] as &[String]]);
    }

    #[test]
    fn pagination_paths_use_human_page_numbers() {
        assert_eq!(
            pagination_paths("assets", 0, 3),
            (
                "assets.html".to_string(),
                None,
                Some("assets/2.html".to_string())
            )
        );
        assert_eq!(
            pagination_paths("assets", 1, 3),
            (
                "assets/2.html".to_string(),
                Some("assets.html".to_string()),
                Some("assets/3.html".to_string())
            )
        );
        assert_eq!(
            pagination_paths("categories/illustration", 2, 3),
            (
                "categories/illustration/3.html".to_string(),
                Some("categories/illustration/2.html".to_string()),
                None
            )
        );
    }

    #[test]
    fn rejects_zero_page_size() {
        let result = generate_docs(
            &RepositoryData::default(),
            "unused".to_string(),
            0,
            BundleStrategy::None,
            None,
            "/",
        );

        assert!(matches!(result, Err(DocsError::InvalidPageSize)));
    }
}
