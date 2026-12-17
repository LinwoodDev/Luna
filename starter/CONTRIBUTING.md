# Contribute to this registry

Use an issue to report a broken download or page, request an asset, or discuss a change. For an asset contribution, open a pull request.

1. Fork this repository, clone your fork, and create a branch such as `add-my-pack`.
2. Create an author with `luna_cli create author YOUR_NAME` if one does not exist.
3. Add your file and use `luna_cli create asset YOUR_NAME PACK_NAME --file ./packs/PACK.zip`, or supply a remote download URL and SHA-256 as described in the README.
4. Edit the asset's `config.toml`. Keep `name`, `author`, and `id` consistent with its directory. Include source and license details so maintainers can review distribution rights.
5. Run `luna_cli check`, `luna_cli build --bundle all`, and `luna_cli preview`. Fix errors before submitting.
6. Commit the source TOML and asset files. Generated `output/` files are ignored. Push your branch and open a PR to `main`; explain the change and link the issue.
7. The **Validate registry** check validates metadata, downloads files, verifies their checksums, and builds the site. Review its logs if it fails. A maintainer reviews the PR and merges it; a successful build on `main` publishes the update.

For a new version, move the old `[current_version]` fields into a `[[previous_versions]]` block and create a new `[current_version]` with its version, changes, download URL, and SHA-256. Keep old files available while old versions remain listed.

Calculate a checksum with `sha256sum FILE` on Linux, `shasum -a 256 FILE` on macOS, or `Get-FileHash FILE -Algorithm SHA256` in PowerShell. Changing file contents requires updating the checksum. `luna_cli check` validates metadata and digest format; `luna_cli build --bundle all` verifies the actual bytes and fails on missing downloads or mismatches.
