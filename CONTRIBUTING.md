# Contribution guide

Thanks for helping improve Luna! You can report a problem, test a development build, write documentation or work on the generator.

For questions, join [Matrix](https://linwood.dev/matrix) or [Discord](https://discord.linwood.dev), or email [contact@linwood.dev](mailto:contact@linwood.dev). Please follow our [Code of Conduct](https://luna.linwood.dev/community/code-of-conduct/).

To publish a pack in a library, follow the [registry contribution guide](https://luna.linwood.dev/docs/v1/contributing/) and the instructions in that registry's repository.

## Give feedback

[Report a bug](https://github.com/LinwoodDev/Luna/issues/new?template=bug_report.yml) or [suggest a feature](https://github.com/LinwoodDev/Luna/issues/new?template=feature_request.yml). For a rendering issue, include the browser, screen size, a screenshot and a small example that reproduces the problem.

## Test development builds

Try a [development build](https://luna.linwood.dev/community/nightly/) in an empty directory. Create a sample library and preview it locally.

```sh
luna_cli init --path my-library
cd my-library
luna_cli check
luna_cli build --bundle all
luna_cli preview
```

Check that you can browse the static pages, search for the sample asset and download it. Include the build version or commit when reporting a problem.

## Write documentation

The documentation site uses Astro and Starlight. Install Node.js 26 and [pnpm](https://pnpm.io/installation) using the version in `docs/package.json`.

```sh
cd docs
pnpm install --frozen-lockfile
pnpm dev
```

Edit pages in `docs/src/content/docs/`. The current guides live in `docs/src/content/docs/docs/v1/`. The community page imports this guide from the repository root. Run `pnpm build` in `docs/` to check your changes.

## Code

### Getting started

Install [Rust with rustup](https://rustup.rs/). The repository selects Rust, rustfmt and Clippy through `rust-toolchain.toml`. Install the shared Linwood styles before building the CLI. From the repository root, run

```sh
pnpm --dir cli install --frozen-lockfile
cargo build --workspace --all-features --locked
```

- `api/` defines the data models, validation and JSON Schema.
- `generator/` writes the static pages.
- `cli/` contains the commands. Edit the library templates in `cli/assets/` and the site styles in `cli/assets/public/style.css`. The build copies `main.css` from the Linwood style package.
- `starter/` contains the files embedded by `luna_cli init`, including the guide for people contributing assets.

### Preview a library

Rebuild the CLI after changing templates or styles. The example includes local SVG files. Bundle them to test previews and verified downloads offline.

```sh
cd example
../target/debug/luna_cli check
../target/debug/luna_cli build --bundle all
../target/debug/luna_cli preview
```

For changes to the site, check a narrow screen as well as a desktop browser. Try a library with a mix of assets with and without thumbnails.

### Run checks

Run these checks from the repository root. The CLI integration tests cover project creation, metadata, generated pages, downloads and checksums.

```sh
cargo fmt --all -- --check
cargo test --workspace --all-features --locked
cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
cargo check -p luna_generator --no-default-features --locked
```

If you change the index format, regenerate the schema and include it in your pull request. CI checks it against the Rust models.

```sh
cargo run -p luna_cli --locked -- schema docs/public/schemas/index-v1.schema.json
```

## Submit a pull request

Fork Luna and create a branch from `develop`. Open a pull request against `develop`, link the relevant issue and describe what you tested. Include screenshots for visual changes. Review the automated checks and address any failures.
