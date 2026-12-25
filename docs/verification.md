# Local verification of the plugin collection

This is the engineering record for [WordPerch #397](https://github.com/StevenBuglione/wordperch/issues/397). All registry traffic for the rehearsals stayed on loopback. They used temporary keys, synthetic identities and disposable state. The production channels are empty. This record grants no release authority.

## Reproducible inputs

| Input | Reviewed value |
| --- | --- |
| Collection consumed by WordPerch | [6ec198585dba00e469a296a031756d202611071c](https://github.com/StevenBuglione/wordperch-plugins/tree/6ec198585dba00e469a296a031756d202611071c) |
| Host migration | [28fe3a81c](https://github.com/StevenBuglione/wordperch/tree/28fe3a81ca1d1cbb92108072d1c30ad37f54b92d) |
| SDK build | [2.8.2 and API 2.8](../sdk.lock), Rust 1.99.0, Cargo 1.99.0, LLD 21.1.8 |
| SDK archive SHA-256 | `6b138a961c8b38414d934153bf96327ef5808ace9807b992530c87c51eb1e8be` |
| [Shelf lock](https://github.com/StevenBuglione/wordperch/blob/28fe3a81c/plugins/shelf.lock) SHA-256 | `4bfb0e0687c98a58319d0eed31f291109a90ef19c47b04fd59a09c3cd8052248` |
| Execution | Linux x86-64, standalone Nix builds, sealed Rust and Python tests, Flutter Studio presets, loopback Distribution and Zot |
| Native rehearsal | Rootless Podman 6.1.4 with a synthetic program. No proprietary executable, prebuilt harness image or account was distributed. |

All eleven components and both JSON files matched the original shelf byte for byte. The new host also exports SDK 2.8.3 with the revised workspace lock. The original collection remains reproducible with its own archived inputs.

## What was exercised

| Delivery | Evidence |
| --- | --- |
| [1. Compatibility](https://github.com/StevenBuglione/wordperch/issues/398) | All shipped API minimums, range rejection, a synthetic signed update pair and refusal of an older version. |
| [2. Independent authors](https://github.com/StevenBuglione/wordperch/issues/399) | The standalone archive built the CLI. Template tests ran inside and outside WordPerch. The sample provider was built, tested and packed without a checkout of the host. Its own temporary publisher key signed both the package and catalog. The real WordPerch host installed it as an active plugin from local Distribution. |
| [3. Wikipedia](https://github.com/StevenBuglione/wordperch/issues/400) | Bundled ID impersonation refused. The permitted publisher updated a local test revision and restored the original with its grants and saved value. |
| [4. Private hosting](https://github.com/StevenBuglione/wordperch/issues/401) | Private CA and scoped Zot access, rotation, revocation and expiry. Each companion artifact used the same boundaries. Revoking access after an update still allowed local rollback. A missing archive object failed recovery without harming the prior copy. |
| [5. Local execution](https://github.com/StevenBuglione/wordperch/issues/402) | Synthetic translator, cancellation, model discovery, streaming, isolation, stop, tool and voice checks. Local preparation and rollback used stand-ins. [Worker procedure](qualification.md). |
| [6. Marketplace](https://github.com/StevenBuglione/wordperch/issues/403) | All twelve Studio layouts exercised consent and cancellation, including semantics and directional TV confirmation. Store restrictions were tested. A disposable registry worker was killed after verification, after journaling, after writing the test package and after committing its origin. Two recovery passes agreed at each boundary. |
| [7. Trust and mirrors](https://github.com/StevenBuglione/wordperch/issues/404) | Separate publisher, verifier and curator keys. The host checked expiry, role overlap, key rollover, altered inputs, platform pins and stale consent. Two local registries agreed on eight immutable objects plus the signed selection. Removing a proof invalidated the mirror. Repeating promotion restored the proof at the same checkpoint. [Procedure](promotion.md). |
| [8. Host cutover](https://github.com/StevenBuglione/wordperch/issues/405) | Verified the package ledger, source lock, test snapshots and packaged server. A synthetic restore over 1 GiB passed. Library, voice and storage updates were rolled back with their original settings. |

## Package coverage

The [collection table](../README.md#the-collection) records exact versions. Each plugin has a manifest and a listing. The independent build formats, lints, tests, packs and checks each crate. The host compares the parsed manifests against the packed WebAssembly and exercises these additional paths.

| Plugin | Host checks |
| --- | --- |
| Wikipedia | Public and private loopback updates, publisher identity, refusal of stale approvals, rollback and offline state |
| Open Library | Metadata and author records, source restrictions and API compatibility |
| Music files | Folder permissions, search, playback, stream limits and listener state |
| S3 storage | Backup delivery, failed copies and recovery of large synthetic libraries |
| Realtime | Voice service controls, interruption, session boundaries and restored settings |
| Stump | Library contract, unsupported versions, identity and reading data |
| Kavita | Scoped library access, content hashes, covers, progress and backup recovery |
| Codex | Signed native inputs, translator transcript, synthetic model discovery, tools, voice and cancellation |
| Claude | Harness contract, isolated synthetic sessions, stream and refusal behavior |
| OpenCode | Harness contract, stream and permission boundaries |
| Antigravity | Embedded program inputs, terminal forms and synthetic voice checks. Still hidden by default. |

## Repeat the checks

Import the pinned archive with `tools/sdk` or pass it a local copy. Prefetch the Nix dependencies once. In a clean checkout run the following.

```bash
cat "$(nix build --offline --no-link --print-out-paths .#validate)"
shelf=$(nix build --offline --no-link --print-out-paths .#shelf)
sample=$(nix build --offline --no-link --print-out-paths .#sample)
cli=$(nix build --offline --no-link --print-out-paths .#cli)
"$cli/bin/wordperch-plugin" check "$shelf"/*.wasm "$sample/sample-provider.wasm"
```

To repeat the community installation, run this in the same shell with a disposable WordPerch host checkout in `WORDPERCH` and the local registry tools installed. The host test starts and stops the loopback registry, signs the component and catalog with a fresh community key, then checks the installed ID, version and status.

```bash
export WORDPERCH_TEST_COMMUNITY="$sample/sample-provider.wasm"
export WORDPERCH_TEST_WIKIPEDIA="$shelf/wikipedia.wasm"
export WORDPERCH_PROMOTE="$PWD/tools/promote"
(cd "$WORDPERCH" && python3 tests/integration/plugin_registry.py)
(cd "$WORDPERCH" && python3 tests/integration/plugin_private.py)
```

For an exact comparison with the initial transfer, use `tools/offline snapshot` with the source revision above and verify against the separate lock digest. Follow [the host procedure](https://github.com/StevenBuglione/wordperch/blob/main/docs/v2.0/platform/plugin-collection.md). Use a disposable runner for the [local registry](local-registry.md), [promotion](promotion.md) and [qualification](qualification.md) checks. Do not send credentials or production artifacts to a test registry.

## Release limits

[Hosted staging](https://github.com/StevenBuglione/wordperch/issues/406) is deferred. No production keys, automatic channel promotion, live provider access, physical device testing or household deployment took place. ARM64 build definitions and rejection of mismatched evidence do not establish native ARM64 qualification. Before advertising a native pair, record the target's own host, helper, translator, program inputs, suite and evidence digests and run the required isolated and separately authorized live checks.
