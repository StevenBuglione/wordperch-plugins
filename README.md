# WordPerch Plugins

Official plugins for [WordPerch](https://github.com/StevenBuglione/wordperch) and a reference for independent publishers running their own signed catalogs.

The server ships a pinned offline copy of this collection. Git tracks the source, listings and locks here. The release channel locks remain empty until a production release is authorized.

See the [verification matrix](docs/verification.md) for the tested revisions and remaining release checks. The [implementation plan](docs/implementation.md) covers independent releases, private catalogs, verified updates and rollback. The server runs WebAssembly components. Only a harness launching a native program needs a local Podman image. No prebuilt vendor images belong here.

## Delivery

The [WordPerch project](https://github.com/users/StevenBuglione/projects/1) tracks [the rollout](https://github.com/StevenBuglione/wordperch/issues/397) and verification for each phase.

1. [Align registry and runtime compatibility for every packaged plugin](https://github.com/StevenBuglione/wordperch/issues/398)
2. [Build an independent plugin with a pinned SDK and CLI bundle](https://github.com/StevenBuglione/wordperch/issues/399)
3. [Publish an independent Wikipedia pilot to an isolated OCI catalog](https://github.com/StevenBuglione/wordperch/issues/400)
4. [Support private OCI sources and a pinned offline plugin shelf](https://github.com/StevenBuglione/wordperch/issues/401)
5. [Qualify native harness releases against exact plugin and program inputs](https://github.com/StevenBuglione/wordperch/issues/402)
6. [Show signed listings and consent before marketplace activation](https://github.com/StevenBuglione/wordperch/issues/403)
7. [Verify channel promotions, signatures, freshness and recovery](https://github.com/StevenBuglione/wordperch/issues/404)
8. [Transfer all eleven plugin implementations and retire duplicate build paths](https://github.com/StevenBuglione/wordperch/issues/405)

See [Contributing](CONTRIBUTING.md) and [Security](SECURITY.md).

## Build without a server

On Linux with Nix flakes, import the SDK once. The importer builds the archive from the exact upstream Git revision in [sdk.lock](sdk.lock) or accepts a copy of the same archive from offline media. It checks the digest before import. The code that runs in the build sandbox only needs this archive, the locked Nix toolchain and the source here.

```bash
tools/sdk
nix build --offline .#sample
nix build --offline --no-link --print-out-paths .#cli
```

For a disconnected build, prefetch the Nix inputs and toolchain on a connected machine and transfer their closure. Use `tools/sdk /media/archive/wordperch-plugin-sdk-2.8.2.tar.gz` instead of the first command. A fresh clone with a cold Nix store needs connectivity for the initial toolchain download.

The sample builds a new provider using an isolated Cargo home and synthetic contract tests. Its output is `result/sample-provider.wasm`. It needs no Podman, running WordPerch server, account or signing key. This is a local development package. Building it never publishes a package or starts a native agent.

[Rehearse a signed catalog on loopback](docs/local-registry.md) with the sample provider and disposable keys.

## The collection

Run `nix build --offline --no-link --print-build-logs .#validate` to check the repository manifest and each plugin ID against the pinned SDK. Use `nix build --offline .#plugin-wikipedia` for one plugin or `nix build --offline .#shelf` for every plugin in [shelf order](shelf.toml). Nix formats, lints, tests and packs the components. Each folder owns its manifest and listing. [Build folders](build-folders.toml) retain the original source paths during compilation for byte reproducibility. See the [original history](https://github.com/StevenBuglione/wordperch/tree/797e47bc5/plugins).

| Package | Version | Role | Execution |
| --- | --- | --- | --- |
| [wordperch-codex](plugins/wordperch-codex) | 1.2.0 | ChatGPT | Wasm adapter, local program build |
| [wordperch-claude](plugins/wordperch-claude) | 1.1.3 | Claude | Wasm adapter, local program build |
| [wordperch-opencode](plugins/wordperch-opencode) | 1.0.2 | OpenRouter / API keys | Wasm adapter, local program build |
| [wordperch-antigravity](plugins/wordperch-antigravity) | 1.1.7 | Antigravity (off by default) | Wasm adapter, local program build |
| [wordperch-stump](plugins/wordperch-stump) | 1.0.0 | Stump | Wasm |
| [openlibrary](plugins/openlibrary) | 2.1.0 | Open Library | Wasm |
| [wikipedia](plugins/wikipedia) | 1.0.0 | Wikipedia | Wasm |
| [wordperch-music-files](plugins/wordperch-music-files) | 1.0.0 | Music files | Wasm |
| [wordperch-video-files](plugins/wordperch-video-files) | 1.1.0 | Video files | Wasm |
| [wordperch-kavita](plugins/wordperch-kavita) | 1.1.0 | Kavita | Wasm |
| [s3-storage](plugins/s3-storage) | 1.0.1 | S3 storage | Wasm |
| [wordperch-realtime](plugins/wordperch-realtime) | 1.1.0 | Your own voice service | Wasm |

All eleven packages retain the same file bytes, permissions and versions as the pre-transfer shelf. `tools/contracts /new/directory` exports manifests, reason strings and three synthetic protocol peers for the host’s isolated tests. The host verifies those vectors and the locked shelf during an update. Native agents never run during a collection build.

## Check an independent update

[The WordPerch integration test](https://github.com/StevenBuglione/wordperch/blob/main/tests/integration/plugin_registry.py) takes the independent package via `WORDPERCH_TEST_WIKIPEDIA`. It generates a local test revision and disposable signing identities. Neither the revision nor those identities are for distribution.

## Keep an independent offline copy

After importing the SDK and prefetching the build inputs once, use a committed revision. The snapshot command ignores uncommitted edits. Both commands build locally with Nix in offline mode. Every destination must be new.

```bash
pin=$(tools/offline snapshot /path/to/archive --revision HEAD)
tools/offline restore /path/to/archive "$pin" /path/to/rehearsal
```

Record the printed lock digest in a separate trusted location. Transfer the snapshot directory to the other machine, including `shelf.lock` and `objects/`. Use that recorded digest at recovery time. Never obtain it from an untrusted mirror. The standalone SDK CLI can also restore a snapshot without Git or Nix using `wordperch-plugin shelf restore ARCHIVE PIN DESTINATION`.

Keep the last working directory until verification and activation finish. The archive covers the plugin shelf only. Save reader state and protected server keys separately with the server backup tools. A mirror outage does not require clearing an installation. No program, account or OCI credentials belong in a shelf.

[Check the translator against a synthetic program transcript](docs/qualification.md) before proposing a native update.

[Verify and recover a local channel mirror](docs/promotion.md) using existing signed objects.
