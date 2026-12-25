use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
    time::{Duration, Instant},
};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

fn serve_once(listener: TcpListener, response: &'static [u8]) -> std::thread::JoinHandle<()> {
    std::thread::spawn(move || {
        // A build can fail before reaching the remote asset.
        listener.set_nonblocking(true).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        let mut stream = loop {
            match listener.accept() {
                Ok((stream, _)) => break stream,
                Err(err) if err.kind() == std::io::ErrorKind::WouldBlock => {
                    assert!(
                        Instant::now() < deadline,
                        "No request reached the test server"
                    );
                    std::thread::sleep(Duration::from_millis(10));
                }
                Err(err) => panic!("Failed to accept request: {err}"),
            }
        };
        stream.set_nonblocking(false).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(5)))
            .unwrap();
        let mut request = [0; 4096];
        let _ = stream.read(&mut request);
        stream.write_all(response).unwrap();
    })
}

struct Registry(PathBuf);

impl Registry {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!(
            "luna-onboarding-{}-{}",
            std::process::id(),
            NEXT_ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&path).unwrap();
        Self(path)
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_luna_cli"))
            .args(args)
            .current_dir(&self.0)
            .env("NO_PROXY", "127.0.0.1,localhost")
            .output()
            .unwrap()
    }

    fn ok(&self, args: &[&str]) -> Output {
        let output = self.run(args);
        assert!(
            output.status.success(),
            "{args:?}: {}{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        output
    }

    fn file(&self, path: &str) -> PathBuf {
        self.0.join(path)
    }
}

impl Drop for Registry {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn starter_builds_with_optional_descriptions_and_pages_path() {
    let registry = Registry::new();
    registry.ok(&["init", "--name", "Demo"]);
    for file in [
        "README.md",
        "CONTRIBUTING.md",
        ".gitattributes",
        ".gitignore",
        ".github/workflows/registry.yml",
        ".github/ISSUE_TEMPLATE/bug_report.yml",
        ".github/pull_request_template.md",
    ] {
        assert!(registry.file(file).is_file(), "Missing {file}");
    }
    registry.ok(&["check"]);
    registry.ok(&["build", "--bundle", "all", "--base-path", "/my-registry/"]);
    let html = fs::read_to_string(registry.file("output/docs/index.html")).unwrap();
    assert!(html.contains("<base href=\"/my-registry/\""));
    assert!(html.contains("href=\"index-v1.json\""));
    assert!(registry.file("output/index-v1.json").is_file());
    assert!(
        fs::read_to_string(registry.file("output/docs/main.css"))
            .unwrap()
            .contains("MIT License")
    );
    assert!(!registry.file("output/index.json").exists());
    assert!(!registry.file("output/docs/index.json").exists());
    let index = fs::read_to_string(registry.file("output/docs/index-v1.json")).unwrap();
    let data: serde_json::Value = serde_json::from_str(&index).unwrap();
    assert_eq!(data["file_version"], 1);
    let url = data["assets"][0]["current_version"]["download_url"]
        .as_str()
        .unwrap();
    assert!(registry.file("output/docs").join(url).is_file());
}

#[test]
fn create_author_and_local_asset_are_ready_to_publish() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    registry.ok(&[
        "create",
        "author",
        "alice",
        "--display-name",
        "Alice",
        "--description",
        "Author",
    ]);
    fs::write(registry.file("pack.txt"), "My asset").unwrap();
    registry.ok(&["create", "asset", "alice", "pack", "--file", "./pack.txt"]);
    let config = registry.file("content/alice/assets/pack/config.toml");
    let mut asset: toml::Value = toml::from_str(&fs::read_to_string(&config).unwrap()).unwrap();
    asset["current_version"]["sha256"] = toml::Value::String(
        asset["current_version"]["sha256"]
            .as_str()
            .unwrap()
            .to_uppercase(),
    );
    fs::write(config, toml::to_string(&asset).unwrap()).unwrap();
    assert!(
        registry
            .file("content/alice/assets/pack/config.toml")
            .is_file()
    );
    assert!(
        !registry
            .file("content/alice/assets/pack/asset.toml")
            .exists()
    );
    registry.ok(&["check"]);
    registry.ok(&["build", "--bundle", "all"]);
}

#[test]
fn init_preserves_existing_files_even_with_force() {
    let registry = Registry::new();
    fs::write(registry.file("README.md"), "My custom guide").unwrap();
    registry.ok(&["init"]);
    assert!(!registry.run(&["init"]).status.success());
    registry.ok(&["init", "--force"]);
    assert_eq!(
        fs::read_to_string(registry.file("README.md")).unwrap(),
        "My custom guide"
    );
}

#[test]
fn metadata_checks_do_not_replace_byte_verification() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    let config = registry.file("content/example/assets/hello/config.toml");
    let text = fs::read_to_string(&config).unwrap();
    let mut value: toml::Value = toml::from_str(&text).unwrap();
    value["current_version"]["sha256"] = toml::Value::String("0".repeat(64));
    fs::write(config, toml::to_string(&value).unwrap()).unwrap();
    registry.ok(&["check"]);
    let output = registry.run(&["build", "--bundle", "all"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Checksum mismatch"));
    assert!(
        !registry
            .file("output/docs/assets/downloads/example/hello/1.0.0/pack.txt")
            .exists()
    );
}

#[test]
fn missing_files_fail_the_build() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    fs::remove_file(registry.file("content/example/assets/hello/pack.txt")).unwrap();
    assert!(!registry.run(&["build", "--bundle", "all"]).status.success());
}

#[test]
fn http_errors_fail_instead_of_being_published_as_files() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/missing.zip", listener.local_addr().unwrap());

    registry.ok(&[
        "create",
        "asset",
        "example",
        "remote",
        "--download-url",
        &url,
        "--sha256",
        &"0".repeat(64),
    ]);
    let server = serve_once(
        listener,
        b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n",
    );
    let output = registry.run(&["build", "--bundle", "all"]);
    server.join().unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("404"));
    assert!(
        !registry
            .file("output/docs/assets/downloads/example/remote/1.0.0/missing.zip")
            .exists()
    );
}

#[test]
fn mixed_thumbnails_and_dates_are_available_in_static_html_and_json() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    let config = registry.file("content/example/assets/hello/config.toml");
    let original = fs::read_to_string(&config).unwrap();
    fs::write(config, format!("thumbnail_url = \"./icon.svg\"\npreview_urls = [\"./icon.svg\"]\n{original}\npublished = 2026-01-03\n")).unwrap();
    fs::write(
        registry.file("icon.svg"),
        "<svg xmlns='http://www.w3.org/2000/svg'/>",
    )
    .unwrap();
    registry.ok(&[
        "create",
        "asset",
        "example",
        "plain",
        "--file",
        "icon.svg",
        "--display-name",
        "Simple",
        "--license",
        "MIT",
    ]);
    registry.ok(&["build", "--bundle", "all", "--base-path", "/library/"]);
    let site = registry.file("output/docs");
    let index = fs::read_to_string(site.join("index-v1.json")).unwrap();
    let data = luna_api::models::RepositoryData::from_index(&index).unwrap();
    data.validate().unwrap();
    let json: serde_json::Value = serde_json::from_str(&index).unwrap();
    assert_eq!(
        json["assets"][0]["current_version"]["published"],
        "2026-01-03"
    );
    assert_eq!(json["assets"][1]["license"], "MIT");
    let thumbnail = data.assets[0].thumbnail.as_ref().unwrap().url.as_str();
    assert!(site.join(thumbnail).is_file());
    for page in ["index.html", "assets.html", "example/index.html"] {
        let html = fs::read_to_string(site.join(page)).unwrap();
        assert!(html.contains(thumbnail));
        assert!(html.contains("aria-hidden=\"true\">S</span>"));
        assert!(html.contains("example/plain/"));
    }
    let html = fs::read_to_string(site.join("example/hello/index.html")).unwrap();
    assert!(html.contains("<time>2026-01-03</time>"));
    assert!(html.contains("Preview 1 of Hello, Luna!"));
    assert!(html.contains(r#"aria-current="page" href="example/hello/""#));
    assert!(html.contains(r#"id="downloadBtn""#));
    assert!(html.contains(r#"href="example/hello/download.html""#));
    assert!(html.contains(r#"href="example/hello/changes.html""#));
    assert!(site.join("example/hello/changes.html").exists());
    assert!(html.contains(r#"type="module" src="navigation.js""#));
    for script in ["navigation.js", "search.js", "download.js"] {
        assert!(site.join(script).is_file());
    }
    assert!(html.contains(r#"href="example/hello/images.html""#));
    let gallery = fs::read_to_string(site.join("example/hello/images.html")).unwrap();
    assert!(gallery.contains(r#"href="example/hello/images.html#content""#));
    assert!(gallery.contains(r#"aria-current="page" href="example/hello/images.html""#));
    let preview = data.assets[0].previews.as_ref().unwrap()[0].url.as_str();
    assert!(site.join(preview).is_file());
    assert!(gallery.contains(&format!(r#"href="{preview}""#)));
    let plain = fs::read_to_string(site.join("example/plain/index.html")).unwrap();
    assert!(plain.contains("License <strong>MIT</strong>"));
    for page in ["index", "changes", "images", "download"] {
        let html = fs::read_to_string(site.join(format!("example/hello/{page}.html"))).unwrap();
        assert_eq!(html.matches("License <strong>CC0-1.0</strong>").count(), 1);
    }
    assert!(!plain.contains("library-notice"));
    assert!(!plain.contains("images.html"));
    assert!(!site.join("example/plain/images.html").exists());
}

#[test]
fn empty_library_bundles_fonts_and_optional_branding() {
    let registry = Registry::new();
    fs::create_dir(registry.file("content")).unwrap();
    let config = registry.file("config.toml");
    fs::write(&config, "name = 'Library'\naccent_color = 'not-a-color'").unwrap();
    let output = registry.run(&["check"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("accent_color"));

    fs::write(
        &config,
        "name = 'Library'\nnotice = 'Demo <only>'\naccent_color = '#75e6b2'\nlogo_url = './mark.svg'",
    )
    .unwrap();
    fs::write(
        registry.file("mark.svg"),
        "<svg xmlns='http://www.w3.org/2000/svg'/>",
    )
    .unwrap();
    registry.ok(&["build", "--bundle", "all", "--base-path", "/library/"]);
    let site = registry.file("output/docs");
    let html = fs::read_to_string(site.join("index.html")).unwrap();
    assert!(html.contains("No assets yet"));
    assert!(html.contains(r#"<aside class="library-notice">Demo &lt;only&gt;</aside>"#));
    assert!(html.contains("--ls-primary: #75e6b2"));
    assert!(html.contains("src=\"./assets/images/logo.svg\""));
    assert!(site.join("assets/images/logo.svg").is_file());
    assert!(site.join("fonts/LICENSE").is_file());
    let css = fs::read_to_string(site.join("fonts/index.css")).unwrap();
    assert!(css.contains("Inter Variable"));
    for url in css.split("url(").skip(1) {
        let path = url.split_once(')').unwrap().0;
        assert!(site.join("fonts").join(path).is_file(), "{path}");
    }
}

#[test]
fn changelog_links_each_release_once() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    let config = registry.file("content/example/assets/hello/config.toml");
    let source = fs::read_to_string(&config).unwrap();
    let mut asset: toml::Value = toml::from_str(&source).unwrap();
    let mut old = asset["current_version"].clone();
    old["name"] = "0.9.0".into();
    old["changes"] = "First beta".into();
    asset["previous_versions"] = toml::Value::Array(vec![old]);
    fs::write(config, toml::to_string(&asset).unwrap()).unwrap();

    registry.ok(&["build", "--bundle", "all"]);
    let site = registry.file("output/docs");
    let html = fs::read_to_string(site.join("example/hello/changes.html")).unwrap();
    assert!(html.contains(r#"aria-current="page" href="example/hello/changes.html""#));
    assert_eq!(html.matches("aria-label=\"Download ").count(), 2);
    assert!(!html.contains("href=\"example/hello/download.html\""));
    assert!(html.contains("First beta"));
    for version in ["1.0.0", "0.9.0"] {
        let path = format!("example/hello/download/{version}.html");
        assert!(html.contains(&format!("href=\"{path}\"")));
        assert!(site.join(path).is_file());
    }
}

#[test]
fn remote_images_require_hashes_even_when_unbundled() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    let config = registry.file("content/example/assets/hello/config.toml");
    let original = fs::read_to_string(&config).unwrap();
    fs::write(
        config,
        format!(
            r#"thumbnail_url = "https://example.com/image.png"
previews = [{{ url = "https://example.com/image.png", sha256 = "bad" }}]
{original}"#
        ),
    )
    .unwrap();
    let output = registry.run(&["build", "--bundle", "none"]);
    assert!(!output.status.success());
    let errors = String::from_utf8_lossy(&output.stderr);
    assert!(errors.contains("thumbnail.sha256"));
    assert!(errors.contains("previews[0].sha256"));
    assert!(
        !registry
            .run(&[
                "create",
                "author",
                "remote",
                "--avatar-url",
                "https://example.com/a.png"
            ])
            .status
            .success()
    );
}

#[test]
fn local_resources_use_registry_paths_and_recheck_changed_files() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    let hash = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    let config = registry.file("content/example/assets/hello/config.toml");
    let original = fs::read_to_string(&config).unwrap();
    fs::write(
        config,
        format!(
            r#"thumbnail = {{ path = "http-icon.png", sha256 = "{hash}" }}
previews = [{{ path = "http-icon.png" }}]
{original}"#
        ),
    )
    .unwrap();
    fs::write(registry.file("http-icon.png"), "abc").unwrap();
    registry.ok(&["create", "author", "local", "--avatar-url", "http-icon.png"]);
    registry.ok(&["build"]);
    let site = registry.file("output/docs");
    let data: serde_json::Value =
        serde_json::from_slice(&fs::read(site.join("index-v1.json")).unwrap()).unwrap();
    let image = &data["assets"][0]["thumbnail"];
    assert_eq!(image["sha256"], hash);
    assert_eq!(
        fs::read(site.join(image["url"].as_str().unwrap())).unwrap(),
        b"abc"
    );
    assert!(site.join("assets/images/authors/local.png").is_file());
    fs::write(registry.file("http-icon.png"), "changed").unwrap();
    let output = registry.run(&["build"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Checksum mismatch"));
}

#[test]
fn rejects_remote_image_with_wrong_bytes() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}/icon.png", listener.local_addr().unwrap());
    registry.ok(&[
        "create",
        "author",
        "remote",
        "--avatar-url",
        &url,
        "--avatar-sha256",
        &"0".repeat(64),
    ]);
    let server = serve_once(
        listener,
        b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\nConnection: close\r\n\r\nabc",
    );
    let output = registry.run(&["build"]);
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Checksum mismatch"));
    server.join().unwrap();
    assert!(
        !registry
            .file("output/docs/assets/images/authors/remote.png")
            .exists()
    );
}

#[test]
fn preview_uses_current_sources_unless_given_a_directory() {
    use std::io::{BufRead, BufReader};
    use std::process::Stdio;

    let registry = Registry::new();
    registry.ok(&["init"]);
    registry.ok(&["build"]);
    let saved = registry.file("output/docs/index-v1.json");
    fs::write(&saved, "stale").unwrap();
    fs::write(registry.file("output/docs/removed.html"), "obsolete").unwrap();
    let config = registry.file("content/example/assets/hello/config.toml");
    let original = fs::read_to_string(&config).unwrap();
    fs::write(config, format!("thumbnail_url = \"./new.svg\"\n{original}")).unwrap();
    fs::write(registry.file("new.svg"), "<svg/>").unwrap();

    let client = reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap();
    for explicit in [false, true] {
        let mut command = Command::new(env!("CARGO_BIN_EXE_luna_cli"));
        command
            .current_dir(&registry.0)
            .args(["preview", "--port", "0"])
            .env("TMPDIR", &registry.0)
            .env("TMP", &registry.0)
            .stdout(Stdio::piped());
        if explicit {
            command.arg("output/docs");
        }
        let mut server = command.spawn().unwrap();
        let mut line = String::new();
        BufReader::new(server.stdout.take().unwrap())
            .read_line(&mut line)
            .unwrap();
        let base = line.trim().strip_prefix("Listening on ").unwrap();
        assert!(base.starts_with("http://127.0.0.1:"));
        let index = client.get(format!("{base}/index-v1.json")).send();
        let removed = client.get(format!("{base}/removed.html")).send();
        let index = index.map(|r| (r.headers().clone(), r.text()));
        let revalidated = index.as_ref().ok().and_then(|(headers, _)| {
            client
                .get(format!("{base}/index-v1.json"))
                .header("If-Modified-Since", headers.get("last-modified")?)
                .send()
                .ok()
        });
        server.kill().unwrap();
        server.wait().unwrap();
        let (headers, body) = index.unwrap();
        assert_eq!(headers["cache-control"], "no-cache");
        let revalidated = revalidated.unwrap();
        assert_eq!(revalidated.status(), 304);
        assert!(revalidated.bytes().unwrap().is_empty());
        let body = body.unwrap();
        if explicit {
            assert_eq!(body, "stale");
            assert_eq!(removed.unwrap().status(), 200);
        } else {
            assert!(body.contains("hello_thumbnail.svg"));
            assert_eq!(removed.unwrap().status(), 404);
        }
        assert_eq!(fs::read_to_string(&saved).unwrap(), "stale");
    }
}

#[test]
fn collection_links_scope_types_and_encode_categories() {
    let registry = Registry::new();
    registry.ok(&["init", "--name", "Demo"]);
    let root = registry.file("config.toml");
    let asset = registry.file("content/example/assets/hello/config.toml");
    fs::write(
        &root,
        format!(
            r#"{}
[collections.notes]
name = "Notes"
[collections.notes.types]
brush = {{ name = "Pen & Ink", categories = ["A + B"], format = "org.example.brush" }}
[collections.games]
name = "Games"
[collections.games.types]
pack = {{ name = "Packs", categories = ["Boards"] }}
"#,
            fs::read_to_string(&root).unwrap()
        ),
    )
    .unwrap();
    let original = fs::read_to_string(&asset).unwrap();
    fs::write(
        &asset,
        format!(
            "collection = \"notes\"\ntype = \"brush\"\n{}",
            original
                .replace("license = \"CC0-1.0\"", "")
                .replace("[\"example\"]", "[\"A + B\"]")
        ),
    )
    .unwrap();
    registry.ok(&["build", "--base-path", "/library/"]);
    let read = |file: &str| fs::read_to_string(registry.file("output/docs").join(file)).unwrap();
    let href = "collections/notes.html?type=brush&amp;category=A+%2B+B";
    let search = read("search.html");
    assert!(search.contains(r#"href="assets.html""#));
    assert!(search.contains(r#"value="notes">Notes</option>"#));
    assert!(search.contains(r#"id="search-advanced""#));
    assert!(search.contains(r#"id="search-categories""#));
    assert!(read("collections/notes.html").contains(r#"id="collection-sort""#));
    assert!(read("example/hello/index.html").contains(r#"class="btn secondary download-details""#));
    assert!(!read("example/hello/index.html").contains("asset-license"));
    for page in [
        "collections/notes.html",
        "example/hello/index.html",
        "example/hello/download.html",
    ] {
        assert!(
            read(page).contains("collections/notes.html#collection-query"),
            "{page}"
        );
    }
    assert!(read("collections/notes.html").contains(href));
    assert!(read("example/hello/index.html").contains(href));
    assert!(!read("collections/games.html").contains("example/hello/"));
}

#[test]
fn rebuild_retires_generated_files_only_after_success() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    registry.ok(&["build"]);
    let site = registry.file("output/docs");
    let file = site.join("assets/downloads/example/hello/1.0.0/pack.txt");
    let page = site.join("example/hello/index.html");
    let index = site.join("index-v1.json");
    let first = fs::read(&index).unwrap();
    assert!(file.is_file() && page.is_file());
    fs::write(site.join("CNAME"), "example.org").unwrap();

    fs::write(
        registry.file("content/example/assets/hello/pack.txt"),
        "changed",
    )
    .unwrap();
    assert!(!registry.run(&["build"]).status.success());
    assert_eq!(fs::read(&index).unwrap(), first);
    assert!(file.is_file() && page.is_file());

    fs::write(
        registry.file("config.toml"),
        "name = 'Library'\nexclude_categories = ['example']",
    )
    .unwrap();
    registry.ok(&["build"]);
    assert!(!file.exists() && !page.exists());
    assert!(!site.join("categories/example.html").exists());
    assert_eq!(
        fs::read_to_string(site.join("CNAME")).unwrap(),
        "example.org"
    );
}

#[test]
fn auto_bundle_leaves_remote_versions_and_images_mode_skips_local_versions() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    registry.ok(&[
        "create",
        "asset",
        "example",
        "zipped",
        "--download-url",
        "https://example.invalid/a.zip",
        "--sha256",
        &"0".repeat(64),
    ]);
    registry.ok(&["build"]);
    let index = registry.file("output/docs/index-v1.json");
    let data = fs::read_to_string(&index).unwrap();
    assert!(data.contains("https://example.invalid/a.zip"));
    assert!(data.contains("./assets/downloads/example/hello/1.0.0/pack.txt"));
    registry.ok(&["build", "--bundle", "images"]);
    assert!(
        fs::read_to_string(index)
            .unwrap()
            .contains("./content/example/assets/hello/pack.txt")
    );
    assert!(
        !registry
            .file("output/docs/assets/downloads/example/hello/1.0.0/pack.txt")
            .exists()
    );
}

#[test]
fn legacy_site_without_a_manifest_is_preserved() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    registry.ok(&["build"]);
    let site = registry.file("output/docs");
    fs::remove_file(site.join(".luna-files.json")).unwrap();
    let result = registry.run(&["build"]);
    assert!(!result.status.success());
    assert!(String::from_utf8_lossy(&result.stderr).contains("fresh output directory"));
    assert!(site.join("example/hello/index.html").is_file());
}

#[test]
fn inspect_accepts_ids_and_rejects_missing_or_ambiguous_names() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    registry.ok(&["get", "asset", "hello"]);
    registry.ok(&["create", "author", "alice"]);
    registry.ok(&[
        "create",
        "asset",
        "alice",
        "hello",
        "--file",
        "content/example/assets/hello/pack.txt",
    ]);
    registry.ok(&["generate"]);
    for cmd in ["index", "get"] {
        let listing = registry.ok(&[cmd, "assets"]);
        assert!(String::from_utf8_lossy(&listing.stdout).contains("alice/hello"));
        let asset = registry.ok(&[cmd, "asset", "example/hello"]);
        assert!(String::from_utf8_lossy(&asset.stdout).contains("example/hello"));
        assert!(!registry.run(&[cmd, "asset", "hello"]).status.success());
        assert!(!registry.run(&[cmd, "asset", "missing"]).status.success());
        assert!(!registry.run(&[cmd, "author", "missing"]).status.success());
    }
}

#[test]
fn categories_with_colliding_or_non_latin_labels_have_distinct_links() {
    let registry = Registry::new();
    registry.ok(&["init"]);
    let file = registry.file("content/example/assets/hello/config.toml");
    let text = fs::read_to_string(&file)
        .unwrap()
        .replace(r#"["example"]"#, r#"["Game Modes","Game-Modes","日本語"]"#);
    fs::write(file, text).unwrap();
    registry.ok(&["build"]);
    let site = registry.file("output/docs");
    let catalog = fs::read_to_string(site.join("categories.html")).unwrap();
    let asset = fs::read_to_string(site.join("example/hello/index.html")).unwrap();
    let pages: Vec<_> = fs::read_dir(site.join("categories")).unwrap().collect();
    assert_eq!(pages.len(), 3);
    for entry in pages {
        let name = entry.unwrap().file_name().into_string().unwrap();
        assert_ne!(name, ".html");
        let href = format!(r#"href="categories/{name}""#);
        assert!(catalog.contains(&href) && asset.contains(&href), "{href}");
    }
}

#[test]
fn published_schema_tracks_the_v1_index() {
    let published: serde_json::Value = serde_json::from_str(include_str!(
        "../../docs/public/schemas/index-v1.schema.json"
    ))
    .unwrap();
    assert_eq!(luna_api::models::schema::index_schema(), published);
}
