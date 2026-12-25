# Contributing

Coordinate changes through the [WordPerch board](https://github.com/users/StevenBuglione/projects/1) and link the relevant issue in your pull request. Use a separate branch for each change. Install Lefthook 2.1+ and Python 3, then run `./tools/dev/setup-hooks` once per clone. Use Conventional Commits such as `fix(wikipedia): preserve publication years`.

Keep each plugin independently versioned. Preserve existing IDs and storage formats. Include synthetic examples, tests for failure cases, and the exact commands and results in your pull request. Explain changes to permissions, licensing, upstream terms and data recipients. Keep rationale in documentation and tests. Rust source follows the [WordPerch conventions](https://github.com/StevenBuglione/wordperch/blob/main/docs/contributing/rust-architecture.md) and contains no comments.

Keep compiled packages outside Git. A reviewed merge grants no permission to sign, publish, spend credits, use an account or deploy. See [Security](SECURITY.md).

## Reproduce a component

Use `tools/sdk` to import the exact archive recorded in `sdk.lock`. See the [private repository walkthrough](templates/repository/README.md) for a smaller project that uses the same CLI.

The collection builder reads plugin folders under `plugins/<id>`. Each manifest owns its identity, version and permissions. `build-folders.toml` maps each ID to its original crate folder. The temporary build layout preserves file names embedded by Rust, including paths from the dependency cache. Never put a private path in that file. The builder checks each ID and rejects symlinks and duplicate paths.

Use these commands in a clean clone with the pinned SDK imported. The first checks the repository with the SDK CLI in an isolated directory. It creates a temporary project under the verified SDK and validates the collection's actual manifest and plugin folders there. The SDK's bare `repo validate` command is for projects initialized inside the extracted kit.

```bash
cat "$(nix build --offline --no-link --print-out-paths .#validate)"
nix build --offline --no-link --print-out-paths .#collection
nix build --offline --no-link --print-out-paths .#plugin-wikipedia
```

Each plugin runs its own formatting, lint, test, component build and package inspection. Native SDK host tests run in the build sandbox. They do not sign in to a service, run a vendor CLI or build a Podman image. Building a translator is one part of qualifying a local agent.

When the workspace membership or dependencies change, regenerate the lock explicitly with
`nix build --offline --no-link --print-out-paths .#lock` and copy Cargo.lock from that output. Review the diff and rerun the collection check. Do not regenerate the lock during packaging.

A successful build creates no release. Channel selections in `channels/` should contain only reviewed, pinned references. No publishing, verification or curation keys are authorized by the initial policy.

## Assemble a disconnected installation

Each directory carries a `listing.toml` with category, icon, display name, summary, what the reader gets, what they should know, and what the plugin sees. The optional `offByDefault` flag preserves release visibility. Put each plugin once in `shelf.toml` in display order. The packaging step derives the ID and filename and refuses a missing, duplicated or extra entry. Version and permissions come from the validated component.

Run `nix build --offline --no-link --print-out-paths .#shelf` after importing the pinned SDK. This assembles the exact packages, curated listings and local block list in a fresh Nix output. The server's separate review and pinning step decides which output to ship. Keep the previous shelf for recovery.
