---
title: Introduction
---

> Welcome to Luna: Lightweight Universal Networked Assets.

## What is Luna?

Luna stands for **Lightweight Universal Networked Assets**.

It lets you keep asset metadata in a Git repository and publish it as a static JSON index plus an optional documentation website. Apps can read the generated index directly from GitHub Pages, Netlify, Vercel, or any static host without a backend.

It uses TOML files for repository, author, and asset metadata. The generated `index-v1.json` is versioned, validated, and documented with a JSON Schema.

Luna uses a namespace system with {author}/{name} to allow for easy organization of assets.

## Why Luna?

Luna is designed to be a simple and easy to use library system for assets.
Current asset systems uses a server to host the asset system which means that you need to have a server running that will be used for fetching which can also be nontransparent to the user.

Luna also doesn't use any login system to allow anonymous access to the assets. All asset changes are done inside the repository and then generated into the static files.

## Get started

Follow [Create a registry](/docs/v1/getting-started/) to install the CLI, create a working project, add your first asset, and publish with GitHub Pages.

`luna_cli init` creates a starter with sample content, contribution instructions, issue forms, PR checks, and a publishing workflow. See [Registry contributions](/docs/v1/contributing/) for the issue and PR process.

## Repository format

```text
config.toml
content/
  codedoctor/
    config.toml
    assets/
      starter-pack/
        config.toml
```

Assets are namespaced as `{author}/{name}`. Luna validates that the stored `id` matches this namespace, that referenced authors exist, that hashes are valid, and that required version metadata is present.
