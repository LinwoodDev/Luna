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
  "versions": [{
    "name": "1.0.0",
    "changes": "First release",
    "published": "2026-01-03",
    "download_url": "./packs/starter.zip",
    "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef"
  }]
}
```

List at least one version in `versions`, newest first. The first entry supplies the main download. The remaining entries appear in the changelog in the order provided.

The generated site links to its own `index-v1.json` in the footer. Publish the contents of `output/docs/` together. With `--bundle all`, this index points to the copied files. Resolve relative URLs against the URL of that index, including any hosting subdirectory. The separate `output/index-v1.json` retains the source paths.

Set `display_name` and `license` in the asset TOML or pass `--display-name` and `--license` to `luna_cli create asset`. Both are optional. The display name leaves the ID and URL unchanged. Each asset may independently provide a `thumbnail` and a list of `previews`. The library uses the first letter of the title for entries without a thumbnail. The generated index stores `published` as a date or datetime string when supplied and `null` otherwise.

The index represents `logo`, `avatar`, `thumbnail`, and each entry in `previews` as a resource object. Read the location from `url`, for example `{"url":"./images/icon.png"}`. An HTTP(S) URL requires a 64-digit hexadecimal `sha256`. Bundling rewrites the URL to a local path and retains any supplied digest.

Luna still reads `logo_url`, `avatar_url`, `thumbnail_url`, and `preview_urls` with local string values. Migrate remote strings to objects with a digest. Custom templates and index consumers should use the new fields, for example `asset.thumbnail.url`.

Use `luna_cli schema` to print the JSON Schema generated from the Rust API structs, or `luna_cli schema docs/public/schemas/index-v1.schema.json` to write it to a file. The published docs site exposes the generated file at `/schemas/index-v1.schema.json`.

Use `luna_cli check` before publishing to catch duplicate IDs, missing authors, drifting asset IDs, invalid URLs, and invalid checksum formats. Use `luna_cli build --bundle all` to verify downloaded files against those checksums.

The Rust API crate can be found [in the `api` folder of the git repository](https://github.com/LinwoodDev/Luna/tree/develop/api).

## Collections and types

One registry can serve several apps. Define collections in the root `config.toml`. Each collection has a display name, an optional short summary and an optional icon using the same resource format as the registry logo. Keep the collection and type keys stable when renaming their labels.

```toml
[collections.notes]
name = "Community notebooks"
summary = "Paper templates and palettes for Butterfly."
icon = { path = "./notes.svg" }

[collections.notes.types.pack]
name = "Packs"
format = "dev.linwood.butterfly.pack"
categories = ["Styles", "Components", "Palettes", "Textures", "Templates"]

[collections.tabletop]
name = "Tabletop games"

[collections.tabletop.types.pack]
name = "Packs"
format = "dev.linwood.setonix.pack"
categories = ["Game Modes", "Boards"]
```

Butterfly uses a single format, `dev.linwood.butterfly.pack`. Templates are a category of pack content. Collections with one type show their categories immediately.

Add the following fields before any version tables in an asset's `config.toml`.

```toml
collection = "notes"
type = "pack"
categories = ["Styles", "Palettes"]
```

Collection and type IDs use lowercase ASCII letters, digits and interior hyphens. The type ID is local to its collection. A format ID is shared across registries and consists of two or more such segments separated by dots. Use a domain you control in reverse order followed by the format name. A registry can use any local type ID for a format.

For example, both `notes/pack` and `school/material` can declare `dev.linwood.butterfly.pack`. The app compares this exact string. Treat categories as discovery labels. A pack that contains templates and palettes still has one format. Category names can vary between registries.

Each classified asset has one collection, one type and zero or more categories allowed by that type. Values are case-sensitive. Assets without either field keep their original categories. The global catalog and category pages span all collections.

Link to `collections/notes.html` or share a selection such as `collections/tabletop.html?type=pack&category=Game+Modes`. Add `&q=mountain` to search within that selection. Collection pages list assets statically and apply query filters with JavaScript. Category labels are part of filtered URLs.

## Adding a self-hosted registry in an app

Publish the contents of `output/docs/` after running `luna_cli build --bundle all`. Web clients also need permission to fetch the index and downloads across origins (CORS).

1. Accept an HTTPS registry directory or a direct index URL. Append `index-v1.json` to directory paths, preserving hosting subdirectories. To support pasted HTML page links, resolve the page's JSON alternate link against its HTML base URL.
2. Check `file_version` and validate the index. Resolve relative downloads and icons against the final index URL.
3. For each asset, look up `collections[asset.collection].types[asset.type].format`. Compare it exactly against the app's supported formats. Skip missing or unknown formats for installation. The Rust API exposes this lookup as `RepositoryData::asset_format`. The identifiers above are suggested conventions for app developers. Luna does not maintain a central registry of formats.
4. Show the index origin, registry name and compatible asset count before saving. Keep the index URL and asset ID together for updates. Two registries may publish the same ID.
5. Verify the downloaded bytes against the version's SHA-256. Check the actual file type and file version with the app importer before installation. A registry can claim any format and supply its own checksums. Neither proves publisher identity.

### Compatibility across releases

Keep the format of an asset stable across releases, including previous versions. Publish a different format under a new asset ID. A client should remember the installed format alongside the source and asset ID, and stop automatic updates if that format changes or disappears. A single index cannot prove what a registry declared previously.

The Luna index version describes the JSON structure. Each app manages its own file versions. An importer can support new pack contents without changing the Luna format ID. Handle unknown optional fields and unsupported formats independently. Use a new index version for incompatible changes to field types or meanings.

The JSON Schema checks the shape of the index. Use `luna_cli check` to verify references to collections, types and allowed categories.
