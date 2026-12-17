---
title: "Build your own"
---

1. Install Git, [Rust via rustup](https://rustup.rs/), [Node.js](https://nodejs.org/), and [pnpm](https://pnpm.io/installation).
2. Clone the repository and enter its root directory. Use Node.js 26 and the pnpm version in `cli/package.json`. Rustup reads `rust-toolchain.toml` automatically.
3. Install the CLI's styles before compiling:

   ```sh
   pnpm --dir cli install --frozen-lockfile
   ```

4. Build the CLI:

   ```sh
   cargo build -p luna_cli --release --locked
   ```

5. The executable is `target/release/luna_cli` (`luna_cli.exe` on Windows). Run it with `--help` to see the available commands.

To try it, enter `example/` and run `../target/release/luna_cli check`, followed by `../target/release/luna_cli build --bundle all` and `../target/release/luna_cli preview`.
