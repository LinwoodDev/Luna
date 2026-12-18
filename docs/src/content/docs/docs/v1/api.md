---
title: API Reference
---

Fetch `index-v1.json` from the registry root and check that `file_version` is `1`. Ignore unknown fields so that new optional metadata can be added within v1. Breaking changes will use a new filename and a matching `file_version`.

```json
{
  "file_version": 1,
  "name": "Linwood Pack Registry",
  "authors": [],
  "assets": []
}
```

Assets use the `{author}/{name}` namespace. Consumers should treat `id`, `author`, `name`, `categories`, and version metadata as the primary fields for discovery and installation.

```json
{
  "id": "codedoctor/starter-pack",
  "author": "codedoctor",
  "name": "starter-pack",
  "display_name": "Starter Pack",
  "license": "CC-BY-4.0",
  "categories": ["texture-pack"],
  "current_version": {
    "name": "1.0.0",
    "changes": "First release",
    "published": "2026-01-03",
    "download_url": "./packs/starter.zip",
    "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
  },
  "previous_versions": []
}
```

The generated site links to its own `index-v1.json` in the footer. Publish the contents of `output/docs/` together. With `--bundle all`, this index points to the copied files. Resolve relative URLs against the URL of that index, including any hosting subdirectory. The separate `output/index-v1.json` retains the source paths.

Set `display_name` and `license` in the asset TOML or pass `--display-name` and `--license` to `luna_cli create asset`. Both are optional. The display name leaves the ID and URL unchanged. Each asset may independently provide a `thumbnail` and a list of `previews`. The library uses the first letter of the title for entries without a thumbnail. The generated index stores `published` as a date or datetime string when supplied and `null` otherwise.

The index represents `logo`, `avatar`, `thumbnail`, and each entry in `previews` as a resource object. Read the location from `url`, for example `{"url":"./images/icon.png"}`. An HTTP(S) URL requires a 64-digit hexadecimal `sha256`. Bundling rewrites the URL to a local path and retains any supplied digest.

Luna still reads `logo_url`, `avatar_url`, `thumbnail_url`, and `preview_urls` with local string values. Migrate remote strings to objects with a digest. Custom templates and index consumers should use the new fields, for example `asset.thumbnail.url`.

Use `luna_cli schema` to print the JSON Schema generated from the Rust API structs, or `luna_cli schema docs/public/schemas/index-v1.schema.json` to write it to a file. The published docs site exposes the generated file at `/schemas/index-v1.schema.json`.

Use `luna_cli check` before publishing to catch duplicate IDs, missing authors, drifting asset IDs, invalid URLs, and invalid checksum formats. Use `luna_cli build --bundle all` to verify downloaded files against those checksums.

The Rust API crate can be found [in the `api` folder of the git repository](https://github.com/LinwoodDev/Luna/tree/main/api).
