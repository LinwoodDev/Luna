<div align="center">

<img src="https://raw.githubusercontent.com/LinwoodDev/Luna/develop/docs/public/img/logo.png" width="350px" />

# Luna

> Lightweight Universal Networked Assets

[![Latest release](https://img.shields.io/github/v/release/LinwoodDev/Luna?color=F0DEAE&style=for-the-badge&logo=github&logoColor=F0DEAE)](https://github.com/LinwoodDev/Luna/releases)
[![GitHub License badge](https://img.shields.io/github/license/LinwoodDev/Luna?color=F0DEAE&style=for-the-badge&logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxOTIiIGhlaWdodD0iMTkyIiBmaWxsPSIjZjBkZWFlIiB2aWV3Qm94PSIwIDAgMjU2IDI1NiI%2BPHJlY3Qgd2lkdGg9IjI1NiIgaGVpZ2h0PSIyNTYiIGZpbGw9Im5vbmUiPjwvcmVjdD48cmVjdCB4PSIzMiIgeT0iNDgiIHdpZHRoPSIxOTIiIGhlaWdodD0iMTYwIiByeD0iOCIgc3Ryb2tlLXdpZHRoPSIxNiIgc3Ryb2tlPSIjZjBkZWFlIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiIGZpbGw9Im5vbmUiPjwvcmVjdD48bGluZSB4MT0iNzYiIHkxPSI5NiIgeDI9IjE4MCIgeTI9Ijk2IiBmaWxsPSJub25lIiBzdHJva2U9IiNmMGRlYWUiIHN0cm9rZS1saW5lY2FwPSJyb3VuZCIgc3Ryb2tlLWxpbmVqb2luPSJyb3VuZCIgc3Ryb2tlLXdpZHRoPSIxNiI%2BPC9saW5lPjxsaW5lIHgxPSI3NiIgeTE9IjEyOCIgeDI9IjE4MCIgeTI9IjEyOCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZjBkZWFlIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiIHN0cm9rZS13aWR0aD0iMTYiPjwvbGluZT48bGluZSB4MT0iNzYiIHkxPSIxNjAiIHgyPSIxODAiIHkyPSIxNjAiIGZpbGw9Im5vbmUiIHN0cm9rZT0iI2ViYmYwZGVhZSIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIiBzdHJva2Utd2lkdGg9IjE2Ij48L2xpbmU%2BPC9zdmc%2B)](https://github.com/LinwoodDev/Luna/blob/develop/LICENSE)
[![GitHub Repo stars](https://img.shields.io/github/stars/LinwoodDev/Luna?color=F0DEAE&logo=github&logoColor=F0DEAE&style=for-the-badge)](https://github.com/LinwoodDev/Luna)
[![Matrix badge](https://img.shields.io/matrix/linwood:matrix.org?style=for-the-badge&color=F0DEAE&logo=matrix&logoColor=F0DEAE&label=Matrix)](https://linwood.dev/matrix)
[![Discord badge](https://img.shields.io/discord/735424757142519848?style=for-the-badge&color=F0DEAE&logo=discord&logoColor=F0DEAE&label=Discord)](https://discord.linwood.dev)
[![Download](https://img.shields.io/github/downloads/LinwoodDev/Luna/total?color=F0DEAE&style=for-the-badge&logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxOTIiIGhlaWdodD0iMTkyIiBmaWxsPSIjZjBkZWFlIiB2aWV3Qm94PSIwIDAgMjU2IDI1NiI%2BPHJlY3Qgd2lkdGg9IjI1NiIgaGVpZ2h0PSIyNTYiIGZpbGw9Im5vbmUiPjwvcmVjdD48cG9seWxpbmUgcG9pbnRzPSI4NiAxMTAuMDExIDEyOCAxNTIgMTcwIDExMC4wMTEiIGZpbGw9Im5vbmUiIHN0cm9rZT0iI2YwZGVhZSIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIiBzdHJva2Utd2lkdGg9IjE2Ij48L3BvbHlsaW5lPjxsaW5lIHgxPSIxMjgiIHkxPSI0MCIgeDI9IjEyOCIgeTI9IjE1MS45NzA1NyIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZjBkZWFlIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiIHN0cm9rZS13aWR0aD0iMTYiPjwvbGluZT48cGF0aCBkPSJNMjE2LDE1MnY1NmE4LDgsMCwwLDEtOCw4SDQ4YTgsOCwwLDAsMS04LThWMTUyIiBmaWxsPSJub25lIiBzdHJva2U9IiNmMGRlYWUiIHN0cm9rZS1saW5lY2FwPSJyb3VuZCIgc3Ryb2tlLWxpbmVqb2luPSJyb3VuZCIgc3Ryb2tlLXdpZHRoPSIxNiI%2BPC9wYXRoPjwvc3ZnPg%3D%3D)](https://luna.linwood.dev)
</div>

<p align="center">
    <a href="https://luna.linwood.dev/"><b>Website</b></a> •
    <a href="https://luna.linwood.dev/downloads/"><b>Download</b></a> •
    <a href="https://linwood.dev/matrix"><b>Matrix</b></a> •
    <a href="https://linwood.dev/discord"><b>Discord</b></a> •
    <a href="https://floss.social/@linwood"><b>Mastodon</b></a> •
    <a href="https://bsky.app/profile/linwood.dev"><b>Bluesky</b></a> •
    <a href="CONTRIBUTING.md"><b>Contribute</b></a>
</p>

---

Luna builds a searchable asset library and a versioned JSON index from TOML files. Publish both on any static host. Visitors can browse previews and download files, and apps can read the [JSON index](https://luna.linwood.dev/docs/v1/api/) directly.

Luna is preparing its first 0.1 release. Check [GitHub releases](https://github.com/LinwoodDev/Luna/releases) for published builds.

## Create your own registry

[Install the Luna CLI](https://luna.linwood.dev/downloads/) or [explore the demo library](https://demo.luna.linwood.dev/).

```sh
luna_cli init --path my-registry --name "My registry"
cd my-registry
luna_cli check
luna_cli preview
```

The starter includes a working example, contribution guide, issue forms, a PR template, automatic validation, and GitHub Pages publishing. Follow the [getting started guide](https://luna.linwood.dev/docs/v1/getting-started/) for installation, adding assets, and enabling Pages and required checks. The executable is named `luna_cli`.

## App integrations

Pack downloads are planned for [Linwood Setonix](https://setonix.linwood.dev) and [Linwood Butterfly](https://butterfly.linwood.dev). To integrate Luna into your own app, see the [API reference](https://luna.linwood.dev/docs/v1/api/).

## Feature status

- [x] Repository validation (`luna_cli check` / `luna_cli validate`)
- [x] JSON Schema output (`luna_cli schema`)
- [x] Bundle files with the generated site
  - [x] Avatars
  - [x] Asset downloads
- [x] Filtering
- [x] Sorting
- [x] Site customization
  - [x] Custom templates
  - [x] Custom navbar links
- [x] Categories
- [ ] Client libraries
  - [ ] Dart

---

## GitHub Actions

You can use Luna in your GitHub Actions workflow to generate your site.

```yaml
steps:
  - uses: actions/checkout@v7
  - uses: LinwoodDev/Luna@4fde2ee59a9315cb5e69d3de13632028ea727e4b
    with:
      command: 'build'
      bundle: 'all'
      path: 'output/docs'
      index_path: 'output/index-v1.json'
```

This example pins the Action to a reviewed commit. When upgrading, update the validation and build references together. The [starter workflow](starter/.github/workflows/registry.yml) validates PRs and publishes to GitHub Pages after merging.

Use `generate` or `docs` for the index or site alone. By default, `build` and `docs` bundle images and local downloads. Use `--bundle all` for a self-contained site with verified remote downloads.

For `command: get` or `command: index`, set `inspect` to `assets` (default), `authors`, `asset` or `author`. Single-item lookups take a `name` such as `example/hello`. For `index`, use `path` to select the JSON file.

### Custom docs templates and public files

You can override the built-in Handlebars templates and bundled public files by passing a custom root directory:

```bash
luna_cli docs output/docs output/index-v1.json --custom-root custom-docs
```

Supported override structure inside `custom-docs`:

- `templates/**/*.hbs`
- `components/**/*.hbs`
- `layouts/**/*.hbs`
- `public/**/*` (for files like `search.js`, `download.js`, `main.css`, ...)

Only files you provide are overridden; all other files still use Luna defaults.

## Project structure

- `api/`: Rust models, repository validation, and JSON Schema generation.
- `generator/`: Rust static site and template library.
- `cli/`: command-line application and embedded website assets.
- `docs/`: Astro and Starlight documentation using shared Linwood styles.
- `starter/`: registry template used by `luna_cli init`.
- `example/`: sample asset repository for testing the CLI.
- `.github/workflows/`: Rust quality checks, release builds and demo generation, documentation, and Docker builds.

The workspace uses the Rust version in `rust-toolchain.toml`, Node.js 26, and pnpm in each `package.json`. Install the CLI's styles before compiling:

```sh
pnpm --dir cli install --frozen-lockfile
cargo build --workspace --all-features --locked
cargo test --workspace --all-features --locked
```

## Contributing

To report bugs, test development builds or improve the docs, see [the contributing guide](CONTRIBUTING.md).

## License

The code is open source and licensed under the [Apache-2.0](./LICENSE) license.
Content in `docs/` is licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/).
