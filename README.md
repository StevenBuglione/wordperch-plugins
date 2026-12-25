# WordPerch Plugins

Official plugins for [WordPerch](https://github.com/StevenBuglione/wordperch) and a reference for independent publishers running their own signed catalogs.

**Under development.** The existing collection still ships with the WordPerch server. This repository has no production registry or released packages yet.

The [implementation plan](docs/implementation.md) covers independent releases, private catalogs, verified updates and rollback. The server runs WebAssembly components. Only a harness launching a native program needs a local Podman image. No prebuilt vendor images belong here.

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

## Wikipedia pilot

The [original implementation and its history](https://github.com/StevenBuglione/wordperch/tree/75f1b8b1e/plugins/wikipedia) are in WordPerch. Core remains authoritative during this comparison. Run `nix build --offline .#plugin-wikipedia` to test and pack the independent source, or `nix build --offline .#shelf` to include the signed-catalog inputs. Compare the digest of `result/wikipedia.wasm` to the reviewed component before testing an update. The pilot matches the bundled component at SHA-256 `39cf289592c86d4d70a334cd5397a34e43e648af707abec3e1d6631f89f4d698`.

The [isolated integration check](https://github.com/StevenBuglione/wordperch/blob/main/tests/integration/plugin_registry.py) takes the independent package via `WORDPERCH_TEST_WIKIPEDIA`. It generates a local test revision and disposable signing identities. Neither the revision nor those identities are for distribution.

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
