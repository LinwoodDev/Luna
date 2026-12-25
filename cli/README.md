# Luna CLI

The CLI validates TOML asset repositories and generates a JSON index and a browsable static website. Run `luna_cli --help` to list commands.

## Build

Install Rust with rustup, Node.js 26, and pnpm using the version in `package.json`. From the repository root:

```sh
pnpm --dir cli install --frozen-lockfile
cargo build -p luna_cli --release --locked
```

The build embeds CSS from `@linwooddev/style`, so install the CLI's JavaScript dependencies before invoking Cargo. The executable is `target/release/luna_cli`.

## Try the example

```sh
cd example
../target/release/luna_cli check
../target/release/luna_cli preview
```

`preview` builds a temporary site from the current registry at startup. Restart it after editing files. It bundles all versions and images by default. Use `--bundle images` to skip version downloads or `--bundle none` to skip all downloads. Pass `--custom-root custom-docs` to test overrides.

The preview server listens on `127.0.0.1` by default. To share it on a trusted network, specify `--host` with the IP address to bind.

Plain `build` and `docs` use `--bundle auto`, which copies images and verifies local downloads while preserving remote download URLs. Use `get assets` to list IDs, `get asset example/hello` to inspect one asset, or `index output/index-v1.json asset example/hello` to inspect a generated index.

To inspect a saved build without regenerating it, run `luna_cli preview output/docs`. The command `luna_cli build --bundle all` writes `output/index-v1.json` and `output/docs/`. See the [CLI guide](https://luna.linwood.dev/docs/v1/intro/) for configuration, template overrides, and asset bundling.
