---
title: Frequently Asked Questions
---

## Do visitors need Luna installed?

No. Publish the contents of `output/docs/` on a static host. Visitors use a browser and apps can fetch `index-v1.json`.

## Why does a download fail even though check passed?

`check` validates the metadata. Run `luna_cli build --bundle all` to verify the bytes. If a local file changed after checkout, check its Git line endings before changing the recorded checksum.

## Where do I put the asset license?

Set `license` in the asset’s `config.toml` before the version tables, or pass `--license` when creating the asset. The header displays the value on each tab. Use the description to link to the full terms.

## How do I remove a published asset?

Remove its asset directory, rebuild the site and replace the remote files. Verify that both the former page and the direct download URL are gone. See [publishing instructions](/docs/v1/getting-started/#choose-what-to-bundle).
