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
../target/release/luna_cli build --bundle all
../target/release/luna_cli preview
```

`build` writes `output/index.json` and `output/docs/`. See the [CLI guide](https://luna.linwood.dev/docs/v1/intro/) for configuration, template overrides, and asset bundling.
