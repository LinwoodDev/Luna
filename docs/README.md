# Luna documentation

The documentation uses Astro and Starlight. Shared Linwood styling, fonts, search, content panels, and download buttons come from `@linwooddev/starlight-style`, matching Butterfly's documentation setup.

## Structure

- `src/content/docs/`: Markdown and MDX pages, including versioned guides in `docs/v1/`.
- `src/content.config.ts`: shared Starlight content collection.
- `src/assets/img/homepage/`: screenshots of the catalog and Alpine pages generated from `example/`.
- `src/components/`: Luna's PWA head and shared download button wrapper. The Linwood plugin provides the footer.
- `src/styles/custom.scss`: Luna's colors and local styles.
- `public/`: logos and static assets.
- `astro.config.mjs`: navigation, integrations, and the PWA configuration.

## Development

Install Node.js 26 and pnpm using the version in `package.json`. Run these commands from the repository root:

```sh
pnpm --dir docs install --frozen-lockfile
pnpm --dir docs dev
```

| Command | Action |
| --- | --- |
| `pnpm --dir docs check` | Check Astro and TypeScript |
| `pnpm --dir docs build` | Check and build the site into `docs/dist/` |
| `pnpm --dir docs preview` | Preview the production build |

CI checks and builds documentation for pull requests and pushes to `main` and `develop`. Pushes to `develop` also deploy the site. The shared style packages are pinned to the same Git commit; update both together and regenerate `pnpm-lock.yaml`.
