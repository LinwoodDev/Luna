use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    process::{Command, Output},
    sync::atomic::{AtomicUsize, Ordering},
};

static NEXT_ID: AtomicUsize = AtomicUsize::new(0);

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
    let index = fs::read_to_string(registry.file("output/docs/index.json")).unwrap();
    let data: serde_json::Value = serde_json::from_str(&index).unwrap();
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
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        stream
            .set_read_timeout(Some(std::time::Duration::from_secs(5)))
            .unwrap();
        let mut request = [0; 4096];
        let _ = stream.read(&mut request);
        stream
            .write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
            .unwrap();
    });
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
    let index = fs::read_to_string(site.join("index.json")).unwrap();
    let data = luna_api::models::RepositoryData::from_index(&index).unwrap();
    data.validate().unwrap();
    let json: serde_json::Value = serde_json::from_str(&index).unwrap();
    assert_eq!(
        json["assets"][0]["current_version"]["published"],
        "2026-01-03"
    );
    assert_eq!(json["assets"][1]["license"], "MIT");
    let thumbnail = data.assets[0].thumbnail_url.as_ref().unwrap();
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
    assert!(html.contains(r#"type="module" src="navigation.js""#));
    for script in ["navigation.js", "search.js", "download.js"] {
        assert!(site.join(script).is_file());
    }
    assert!(html.contains(r#"href="example/hello/images.html""#));
    let gallery = fs::read_to_string(site.join("example/hello/images.html")).unwrap();
    assert!(gallery.contains(r#"href="example/hello/images.html#content""#));
    assert!(gallery.contains(r#"aria-current="page" href="example/hello/images.html""#));
    let preview = &data.assets[0].preview_urls.as_ref().unwrap()[0];
    assert!(site.join(preview).is_file());
    assert!(gallery.contains(&format!(r#"href="{preview}""#)));
    let plain = fs::read_to_string(site.join("example/plain/index.html")).unwrap();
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
    assert_eq!(html.matches("aria-label=\"Download ").count(), 2);
    assert!(!html.contains("href=\"example/hello/download.html\""));
    assert!(html.contains("First beta"));
    for version in ["1.0.0", "0.9.0"] {
        let path = format!("example/hello/download/{version}.html");
        assert!(html.contains(&format!("href=\"{path}\"")));
        assert!(site.join(path).is_file());
    }
}
