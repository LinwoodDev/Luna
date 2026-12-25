---
title: Create a registry
---

Luna keeps asset metadata in TOML files and builds a static website and JSON index. A registry needs no backend or login system.

## Install Luna

The executable is called `luna_cli`. Use a binary from a [GitHub release](https://github.com/LinwoodDev/Luna/releases) when available, or follow [Build your own](/downloads/build-your-own/). Building from source requires Rust, Node.js 26, and the pnpm version in `cli/package.json`. Once installed, registry authors only need the CLI.

Alternatively, use the Docker image in an existing registry directory:

```sh
docker run --rm -v "$PWD:/workspace" -w /workspace linwooddev/luna:dev check
```

The `dev` image follows development builds. After a release, replace `:dev` with the published tag, for example `linwooddev/luna:v0.1.0`.

## Create a project

```sh
luna_cli init --path my-registry --name "My registry"
cd my-registry
luna_cli check
luna_cli preview
```

Open http://127.0.0.1:8000. The starter includes a working example asset, a README, contribution instructions, issue forms, a PR template, and a GitHub Actions workflow. `init` creates files; it does not create a remote GitHub repository or enable repository settings. Existing files are preserved. `--force` replaces only the root `config.toml`.

Change the registry name, summary, description, categories, and navigation links in `config.toml`. Remove `content/example/` once you have added your own assets.

## Customize your library

To replace the Luna logo and accent, add these optional fields near the top of the registry's `config.toml`, before any table headers.

```toml
logo = { path = "logo.svg" }
accent_color = "#75e6b2"
```

Add the logo file alongside `config.toml` and choose a six-digit hex color that stands out against the dark background. The default image bundling copies the logo into the static output. Inter Variable and its license are included locally in every build.

To display a plain-text message above the navigation on every page, set `notice` in the same section of `config.toml`. The message also appears in `index-v1.json` as the top-level `notice` field. Omit the field to hide the banner.

## Add an author and asset

```sh
luna_cli create author alice --display-name "Alice"
mkdir -p packs
```

Copy your actual file into `packs/my-pack.zip`, then create the metadata:

```sh
luna_cli create asset alice my-pack --file ./packs/my-pack.zip --version-name 1.0.0
```

`--file` is relative to the registry root and calculates SHA-256. Use paths without spaces. The generated metadata is at `content/alice/assets/my-pack/config.toml`:

```toml
name = "my-pack"
author = "alice"
id = "alice/my-pack"
description = "Describe the contents, source, and license of your pack."
categories = ["template"]
previous_versions = []

[current_version]
name = "1.0.0"
changes = "Initial release"
download_url = "./packs/my-pack.zip"
sha256 = "REPLACE_WITH_THE_REAL_64_CHARACTER_DIGEST"
```

The CLI writes the real digest when using `--file`; the placeholder above explains the field and must not be copied as a valid checksum. `name`, `author`, and `id` must agree with the directory names. Optional descriptions may be omitted. Include license and source information for contributors and users.

Use `display_name` for the title visitors see and `license` for the terms shown next to the author on each asset tab. Set `thumbnail` for an icon and `previews` for a list of full-size images. An asset without a thumbnail gets a colored initial based on its ID. It can still have full-size previews.

For a remote download, pass `--download-url https://example.com/my-pack.zip --sha256 YOUR_DIGEST` instead of `--file`. Replace the example URL and digest with real values. Without either option, `create asset` creates metadata for you to finish; fill in the URL and checksum before validating.

Compute SHA-256 with `sha256sum FILE` on Linux, `shasum -a 256 FILE` on macOS, or `Get-FileHash FILE -Algorithm SHA256` in PowerShell.

## Images

Add image fields before `[current_version]` in the asset configuration. Local paths resolve from the registry root, where you run Luna. Use forward slashes and avoid whitespace. A leading `./` is optional.

```toml
thumbnail = { path = "images/icon.png" }
previews = [
  { path = "images/detail.png" },
  { url = "https://example.com/preview.png", sha256 = "REPLACE_WITH_THE_REAL_64_CHARACTER_DIGEST" },
]
```

The same format works for the registry's `logo` and an author's `avatar`. When creating an author, pass a local path or URL to `--avatar-url` and the digest to `--avatar-sha256`. HTTP(S) images require SHA-256. For local images you can omit it or supply it to catch unexpected changes.

The default build and `--bundle all` verify each supplied image digest before publishing. With `--bundle none`, the browser loads images directly without verifying their contents. Local files must then be served at the referenced paths.

## Check and preview

```sh
luna_cli check
luna_cli preview
```

`preview` builds a fresh temporary site on startup. It listens on `127.0.0.1` by default. To share the preview on a trusted network, pass `--host` with your network interface’s IP address. Restart it after edits. By default it bundles all images and versions. Use `luna_cli preview --bundle images` to skip version downloads or `luna_cli preview --bundle none` to work offline.

To save a site for publishing and inspect those exact files, run

```sh
luna_cli build --bundle all
luna_cli preview output/docs
```

`check` validates metadata, names, URLs, and digest format. It does not download files. `build --bundle all` also downloads or copies files and verifies the actual bytes. Missing files, HTTP errors, and checksum mismatches fail the build. Image bundling also fails if a referenced image cannot be fetched. `--bundle none` builds without fetching files, which is useful when working offline, but does not verify downloads.

`output/index-v1.json` keeps original download URLs. `output/docs/index-v1.json` contains the URLs of bundled files. Publish the entire `output/docs/` directory for a bundled registry. The `output/` directory is ignored by Git.

### Choose what to bundle

| Mode | Images | Local downloads | Remote downloads |
| --- | --- | --- | --- |
| `auto` (default for build and docs) | Copy | Copy and verify | Keep URLs |
| `all` (default for preview) | Copy | Copy and verify | Fetch and verify |
| `images` | Copy | Keep URLs | Keep URLs |
| `none` | Keep URLs | Keep URLs | Keep URLs |

Serve any unbundled local files yourself. For browser verification of unbundled remote downloads, the remote server must allow cross-origin requests.

Luna tracks generated files in `output/docs/.luna-files.json`. Keep that file locally between builds. A successful rebuild removes obsolete generated pages and downloads while preserving unrelated files such as `CNAME`. If you are upgrading an older site without a manifest, build into a fresh directory with `luna_cli build output/new-site --bundle all`. Configure your host to remove old files when replacing the site.

## Publish with GitHub Pages

1. Create an empty GitHub repository with `main` as its default branch.
2. In **Settings → Pages**, choose **GitHub Actions** as the source.
3. Initialize and push your project, replacing the URL:

   ```sh
   git init -b main
   git add .
   git commit -m "Create asset registry"
   git remote add origin https://github.com/YOUR_ACCOUNT/YOUR_REGISTRY.git
   git push -u origin main
   ```

4. The starter workflow runs **Validate registry**, then **Publish registry** after success. Open its deployment URL in the Actions tab. Your index is at `https://YOUR_ACCOUNT.github.io/YOUR_REGISTRY/index-v1.json`.
5. Add a branch protection rule or ruleset requiring PRs and **Validate registry** before merging. Require review if another maintainer is available. GitHub settings are separate from the files Luna generates.

Every PR validates metadata, verifies downloads, and builds the site. It uploads a `registry-site` artifact for review. Publishing runs only on `main`, after checks pass. Fork PRs do not need deployment secrets.

The starter pins both Luna steps in `.github/workflows/registry.yml` to one commit. Update the two references together when upgrading.

For a different default branch, change the workflow's push branch and both publishing conditions. For a custom domain, set the repository variable `LUNA_BASE_PATH` to `/`. For other static hosts, run `luna_cli build --bundle all --base-path /` and upload `output/docs/`.

The workflow sets the base path for a Pages project automatically. When building manually for `https://OWNER.github.io/REPO/`, use `--base-path /REPO/`. Build without that option when previewing at localhost.

See [Registry contributions](/docs/v1/contributing/) for issues, pull requests, and updates, and [GitHub's Pages guide](https://docs.github.com/en/pages/getting-started-with-github-pages/using-custom-workflows-with-github-pages) for hosting settings.
