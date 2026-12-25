# My Luna registry

This registry includes a working sample asset, issue forms, pull request checks, and GitHub Pages publishing.

## Try it locally

Install the current Luna CLI using the [installation guide](https://luna.linwood.dev/downloads/). The executable is named `luna_cli`; no Rust or Node.js installation is needed when using a downloaded binary or the Docker image.

```sh
luna_cli check
luna_cli preview
```

Open http://127.0.0.1:8000. Restart the preview after edits. Run `luna_cli build --bundle all` to save the site and its bundled JSON index in `output/docs/`. `output/index-v1.json` contains the original download URLs; publish `output/docs/` when bundling files.

Edit `config.toml` to set your registry name and summary. The sample is in `content/example/`; remove that directory when your own assets are ready. Sample content is available under CC0-1.0. Set `license` in each asset’s `config.toml` to show its terms beside the author. Keep the sample’s `.gitattributes` rule while using the example so Git preserves its checksum on Windows.

## Add your first asset

```sh
luna_cli create author alice --display-name "Alice"
mkdir -p packs
```

Copy your asset to `packs/my-pack.zip`, then run:

```sh
luna_cli create asset alice my-pack --file ./packs/my-pack.zip --version-name 1.0.0
luna_cli check
luna_cli build --bundle all
```

Luna calculates SHA-256 for a local file. Use paths without spaces inside this repository. Edit `content/alice/assets/my-pack/config.toml` to add a description, categories, source, and license information in the description. For remote files, use `--download-url https://example.com/my-pack.zip --sha256 YOUR_64_CHARACTER_DIGEST` instead of `--file`. Supply a real URL and checksum.

## Publish on GitHub

1. Create an empty GitHub repository with `main` as its default branch. Commit these files and push them there. `luna_cli init` creates files; initialize Git separately with `git init -b main` if needed.
2. Under **Settings → Pages**, select **GitHub Actions** as the source before the first publishing run.
3. The included workflow checks every PR and publishes after a successful push to `main`. If you use another default branch, update both the branch trigger and deployment conditions in `.github/workflows/registry.yml`.
4. Your site is normally at `https://OWNER.github.io/REPOSITORY/` and its index at `https://OWNER.github.io/REPOSITORY/index-v1.json`. Open the deployment URL in the Actions run to confirm it.
5. For a custom domain, set the repository variable `LUNA_BASE_PATH` to `/` and configure the domain in Pages. For other hosts, build with `--base-path /` and upload `output/docs/`.
6. Add a branch protection rule or ruleset for `main` requiring the **Validate registry** check and pull requests before merging. For a team, also require review. Configure this in GitHub; workflows cannot enable repository settings by themselves.

PRs upload a `registry-site` artifact for review and do not publish. Serve the artifact at the configured base path, or rebuild locally without `--base-path` to preview at localhost.

The validation and build steps pin Luna to the same commit. When upgrading, update both references in `.github/workflows/registry.yml` together.

See [CONTRIBUTING.md](CONTRIBUTING.md) for issues, pull requests, and version updates.
