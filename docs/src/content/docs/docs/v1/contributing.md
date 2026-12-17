---
title: Registry contributions
---

A registry created by `luna_cli init` includes issue forms and a PR template. Its `CONTRIBUTING.md` describes the contribution process. These files belong to your asset registry; contributing to the Luna software itself is described in the [community guide](/community/contributing/).

## Issues

Open an issue to report a broken download or page, request a pack or version update, or discuss a large change. Include the asset ID, relevant URL, expected behavior, and any error message. Maintainers can use labels such as `bug`, `asset`, and `good first issue` to organize work.

## Pull requests

1. Fork the registry, clone your fork, and create a branch for the change.
2. Add an author if needed, then create an asset or edit existing metadata. See [Create a registry](/docs/v1/getting-started/).
3. Run `luna_cli check`, `luna_cli build --bundle all`, and `luna_cli preview`.
4. Commit source metadata and assets, push the branch, and open a PR to the registry's default branch. Describe the change and link the issue.
5. The **Validate registry** check runs automatically. Open its logs to diagnose failures, and use the uploaded `registry-site` artifact to review generated files. You can also build locally to preview the site.
6. A maintainer reviews the license, source, metadata, and generated pages. After merging, the publishing workflow builds the accepted changes and updates the site.

Configure required checks in GitHub's branch protection settings or rulesets. Include **Validate registry**, require PRs, and require approval when a team can provide reviews. A workflow alone does not prevent merging a failed PR.

## Update an asset version

Move the old `[current_version]` fields to a `[[previous_versions]]` block. Add a new `[current_version]` containing the new version, changelog, download URL, and checksum. Keep old files available while their versions are listed.

Calculate a new checksum whenever the file changes. `check` verifies digest format; `build --bundle all` verifies the file contents. Use a real, reachable download URL or a relative file committed in the registry. Include source and license details so maintainers can approve redistribution.
