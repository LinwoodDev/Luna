<div align="center">

<img src="https://raw.githubusercontent.com/LinwoodDev/Luna/develop/docs/public/img/logo.png" width="350px" />

# Luna

> WIP: Lightweight Universal Networked Assets

[![Latest release)](https://img.shields.io/github/v/release/LinwoodDev/Luna?color=F0DEAE&style=for-the-badge&logo=github&logoColor=F0DEAE)](https://github.com/LinwoodDev/Luna/releases)
[![GitHub License badge](https://img.shields.io/github/license/LinwoodDev/Luna?color=F0DEAE&style=for-the-badge&logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxOTIiIGhlaWdodD0iMTkyIiBmaWxsPSIjZjBkZWFlIiB2aWV3Qm94PSIwIDAgMjU2IDI1NiI%2BPHJlY3Qgd2lkdGg9IjI1NiIgaGVpZ2h0PSIyNTYiIGZpbGw9Im5vbmUiPjwvcmVjdD48cmVjdCB4PSIzMiIgeT0iNDgiIHdpZHRoPSIxOTIiIGhlaWdodD0iMTYwIiByeD0iOCIgc3Ryb2tlLXdpZHRoPSIxNiIgc3Ryb2tlPSIjZjBkZWFlIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiIGZpbGw9Im5vbmUiPjwvcmVjdD48bGluZSB4MT0iNzYiIHkxPSI5NiIgeDI9IjE4MCIgeTI9Ijk2IiBmaWxsPSJub25lIiBzdHJva2U9IiNmMGRlYWUiIHN0cm9rZS1saW5lY2FwPSJyb3VuZCIgc3Ryb2tlLWxpbmVqb2luPSJyb3VuZCIgc3Ryb2tlLXdpZHRoPSIxNiI%2BPC9saW5lPjxsaW5lIHgxPSI3NiIgeTE9IjEyOCIgeDI9IjE4MCIgeTI9IjEyOCIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZjBkZWFlIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiIHN0cm9rZS13aWR0aD0iMTYiPjwvbGluZT48bGluZSB4MT0iNzYiIHkxPSIxNjAiIHgyPSIxODAiIHkyPSIxNjAiIGZpbGw9Im5vbmUiIHN0cm9rZT0iI2ViYmYwZGVhZSIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIiBzdHJva2Utd2lkdGg9IjE2Ij48L2xpbmU%2BPC9zdmc%2B)](https://github.com/LinwoodDev/Luna/blob/main/LICENSE)
[![GitHub Repo stars](https://img.shields.io/github/stars/LinwoodDev/Luna?color=F0DEAE&logo=github&logoColor=F0DEAE&style=for-the-badge)](https://github.com/LinwoodDev/Luna)
[![Matrix badge](https://img.shields.io/matrix/linwood:matrix.org?style=for-the-badge&color=F0DEAE&logo=matrix&logoColor=F0DEAE&label=Matrix)](https://linwood.dev/matrix)
[![Discord badge](https://img.shields.io/discord/735424757142519848?style=for-the-badge&color=F0DEAE&logo=discord&logoColor=F0DEAE&label=Discord)](https://discord.linwood.dev)
[![Download](https://img.shields.io/github/downloads/LinwoodDev/Luna/total?color=F0DEAE&style=for-the-badge&logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHdpZHRoPSIxOTIiIGhlaWdodD0iMTkyIiBmaWxsPSIjZjBkZWFlIiB2aWV3Qm94PSIwIDAgMjU2IDI1NiI%2BPHJlY3Qgd2lkdGg9IjI1NiIgaGVpZ2h0PSIyNTYiIGZpbGw9Im5vbmUiPjwvcmVjdD48cG9seWxpbmUgcG9pbnRzPSI4NiAxMTAuMDExIDEyOCAxNTIgMTcwIDExMC4wMTEiIGZpbGw9Im5vbmUiIHN0cm9rZT0iI2YwZGVhZSIgc3Ryb2tlLWxpbmVjYXA9InJvdW5kIiBzdHJva2UtbGluZWpvaW49InJvdW5kIiBzdHJva2Utd2lkdGg9IjE2Ij48L3BvbHlsaW5lPjxsaW5lIHgxPSIxMjgiIHkxPSI0MCIgeDI9IjEyOCIgeTI9IjE1MS45NzA1NyIgZmlsbD0ibm9uZSIgc3Ryb2tlPSIjZjBkZWFlIiBzdHJva2UtbGluZWNhcD0icm91bmQiIHN0cm9rZS1saW5lam9pbj0icm91bmQiIHN0cm9rZS13aWR0aD0iMTYiPjwvbGluZT48cGF0aCBkPSJNMjE2LDE1MnY1NmE4LDgsMCwwLDEtOCw4SDQ4YTgsOCwwLDAsMS04LThWMTUyIiBmaWxsPSJub25lIiBzdHJva2U9IiNmMGRlYWUiIHN0cm9rZS1saW5lY2FwPSJyb3VuZCIgc3Ryb2tlLWxpbmVqb2luPSJyb3VuZCIgc3Ryb2tlLXdpZHRoPSIxNiI%2BPC9wYXRoPjwvc3ZnPg%3D%3D)](https://luna.linwood.dev)
</div>

<p align="center">
    <a href="http://luna.linwood.dev"><b>Website</b></a> •
    <a href="http://luna.linwood.dev/downloads"><b>Download</b></a> •
    <a href="https://linwood.dev/matrix"><b>Matrix</b></a> •
    <a href="https://go.linwood.dev/discord"><b>Discord</b></a> •
    <a href="https://floss.social/@linwood"><b>Mastodon</b></a> •
    <a href="https://bsky.app/profile/linwood.dev"><b>Bluesky</b></a> •
    <a href="CONTRIBUTING.md"><b>Contribute</b></a>
</p>

---

**This project is still in development and not ready for production use. Please join the matrix or discord server for updates!**

Luna stands for **Lightweight Universal Networked Assets**.

It is a static asset registry generator: you store asset metadata in TOML, Luna builds a versioned JSON index and an optional browsable documentation website. Apps can consume the index without a backend, login system, or custom server.
Read more in the [documentation](https://luna.linwood.dev/docs/v1/intro).

## Create your own registry

```sh
luna_cli init --path my-registry --name "My registry"
cd my-registry
luna_cli check
luna_cli build --bundle all
luna_cli preview
```

The starter includes a working example, contribution guide, issue forms, a PR template, automatic validation, and GitHub Pages publishing. Follow the [getting started guide](https://luna.linwood.dev/docs/v1/getting-started/) for installation, adding assets, and enabling Pages and required checks. The executable is named `luna_cli`.

## Official Apps

Planned:

- [Linwood Setonix](https://setonix.linwood.dev) to download packs
- [Linwood Butterfly](https://butterfly.linwood.dev) to download packs

*but you can just implement the api in your own app!*

## Current Status

The basic CLI with the basic API and website is functional.
The API is not yet stable, but the CLI is usable.

Current todos:

- [x] Repository validation (`luna_cli check` / `luna_cli validate`)
- [x] JSON Schema output (`luna_cli schema`)
- [x] Implement a bundling system to host assets in the docs
  - [x] Avatars
  - [x] Asset items
- [x] Filtering
- [ ] Sorting
- [x] More customization options
  - [x] Custom templates
  - [x] Custom navbar links
- [x] Categories
- [ ] More language library support
  - [ ] Dart

---

## GitHub Actions

You can use Luna in your GitHub Actions workflow to generate your site.

```yaml
steps:
  - uses: actions/checkout@v7
  - uses: LinwoodDev/Luna@develop
    with:
      command: 'build'
      path: 'output/docs'
      index_path: 'output/index.json'
```

This development example uses `@develop`; pin a release containing the required features or a full commit SHA for reproducible builds. The [starter workflow](starter/.github/workflows/registry.yml) validates PRs and publishes to GitHub Pages after merging.

If you only want to generate the index or docs separately, you can use the `generate` or `docs` commands.

### Custom docs templates and public files

You can override the built-in Handlebars templates and bundled public files by passing a custom root directory:

```bash
luna_cli docs output/docs output/index.json --custom-root custom-docs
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
- `example/`: sample asset repository for testing the CLI.
- `.github/workflows/`: Rust quality checks, release builds and demo generation, documentation, and Docker builds.

The workspace uses the Rust version in `rust-toolchain.toml`, Node.js 26, and pnpm in each `package.json`. Install the CLI's styles before compiling:

```sh
pnpm --dir cli install --frozen-lockfile
cargo build --workspace --all-features --locked
cargo test --workspace --all-features --locked
```

## Contributing

We are happy to see that you are interested in contributing to Luna.
To get started, visit [the contributing guide](CONTRIBUTING.md).

## License

The code is open source and licensed under the [Apache-2.0](./LICENSE) license.
All content in `docs/` are licensed under the [CC-BY-SA-4.0](./BRANDING_LICENSE) license.
