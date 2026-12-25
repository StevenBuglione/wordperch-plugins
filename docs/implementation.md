# WordPerch Plugins

**Approved design · [Implementation and verification record](verification.md)**

Based on [WordPerch main at 89bc06cb5](https://github.com/StevenBuglione/wordperch/tree/89bc06cb59f72077b2b2b6bfe5fff8bb9825c7bd). Track delivery in [WordPerch #397](https://github.com/StevenBuglione/wordperch/issues/397). This describes the target architecture. Check the linked issues for implementation status and test results.

## 01 · The product decision

A developer should be able to publish a dictionary from a laptop, a school should be able to run a private catalog, and a reader should see one trustworthy Install button for a complex voice assistant. All three use the same packaging and discovery system. Only an integration that launches a local native program needs Podman.

Start with **two Git repositories and one publishing tool**. Keep runtime contracts in `wordperch`. Make `wordperch-plugins` the home for first-party implementations, their tests, release selections and marketplace presentation. A separate Git repository per plugin, a separate catalog service and a hosted account system are all unnecessary for the first release.

Git records what people review. An OCI registry distributes signed artifacts. The WordPerch server decides what may run. Clients receive typed data through the existing API. No installation needs to clone Git, run Cargo or execute publisher workflows.

## 02 · Ownership and dependencies

| Owner | Owns | Must work independently |
|---|---|---|
| `wordperch` | WIT, manifest schema, SDK, CLI, trusted qualification runner, Rust host, admin API, Flutter, migrations, sandbox policy, offline shelf pin | Build and start offline from pinned inputs even if the plugin repository or registry disappears |
| `wordperch-plugins` | Official plugin source, fixtures, optional program recipes, marketplace copy, reviewed channel selections and release history | Build against a pinned SDK without an adjacent WordPerch checkout |
| Independent publisher | Any subset of supported plugin kinds, own keys, hosting, catalog and release process | Publish and operate without registration with WordPerch or a fork of the official collection |
| Installation owner | Trusted repositories, credentials, plugin grants, selected channels, vendor approvals and update policy | Keep reading through an outage, decline an update, remove a source and retain data |

**No circular build.** Publish a versioned SDK and testing bundle from core first. The plugin build consumes that immutable bundle. Core later consumes an explicit shelf snapshot. Neither build checks out the other repository's moving branch. A new plugin fitting an existing contract needs no server release. A new host capability needs a contract and runtime release first.

The existing SDK lives in a private Cargo workspace at version `0.0.0`. For the pilot, export a self-contained SDK archive containing WIT, the shared manifest modules, Rust crates, CLI and test fixtures, with a pinned revision and checksum. Test extraction under a different path with no checkout available. Decide separately whether to distribute SDK crates through crates.io. Avoid maintaining a second copy of WIT.

## 03 · Repository layout

```text
wordperch-plugins/
  README.md                 start with a sample and a local catalog
  CONTRIBUTING.md           ownership, review and release rules
  SECURITY.md               incident reporting and key rotation
  AGENTS.md                 same code conventions and isolation rules
  .github/CODEOWNERS                review owners for plugins, policy and channels
  Cargo.toml
  Cargo.lock
  flake.nix
  flake.lock
  sdk.lock                  SDK release, digest, WIT and toolchain pins
  repository.json           repository ID and publisher
  plugins/
    wikipedia/
      Cargo.toml
      plugin.json           authoritative plugin manifest
      listing.toml          marketplace copy and approved icon identifier
      src/
      tests/
      fixtures/
    example-agent/
      Cargo.toml
      plugin.json
      listing.toml
      src/
      tests/
      fixtures/
      program/              only for a managed local program
        recipe.json
        qualification.json
        upstream.toml       permitted version source and update rules
  channels/
    stable.lock
    beta.lock
    nightly.lock
  policy/
    publishers.toml         authorized repository paths and plugin IDs
    blocked.json            scoped emergency denials
  templates/
    plugin/
    repository/
  tools/                    thin wrappers around the versioned CLI
```

One directory per plugin ID. Retain every existing ID exactly. Categories, display names and folder moves must never change a user's plugin identity. Each plugin has its own semantic version. A shared SDK or lockfile change rechecks every affected plugin. A listing-only edit changes the catalog revision without silently replacing executable bytes.

**One source for every field.** Generate compatibility, permissions and capabilities from the packed manifest. Use listing data for explanatory copy. Derive platform support, download sizes and vendor notices from verified inputs. Refuse conflicting fields. Keep built artifacts, vendor executables, user profiles, private keys, registry tokens and test recordings out of Git. License and redistribution review are per package and dependency.

A repository may also be catalog-only. It can select existing signed packages mirrored to its own registry, preserving original manifests and signatures. Require publisher verification and redistribution permission. A curator signs the selection separately. This preserves the current same-registry rule and avoids sending credentials to arbitrary hosts.

## 04 · Determine execution from capabilities

| Example | Installed artifact | Required checks | Podman |
|---|---|---|---|
| Wikipedia or Open Library | Wasm facts provider | Manifest, facts contract, host-mediated network, source attribution | No |
| Kavita or Stump | Wasm library adapter | Permissions, library contract, stable IDs, reconnect and progress | No |
| Music files or S3 | Wasm service | Scoped storage, appropriate functional and recovery tests | No |
| Realtime voice connected to a remote service | Wasm voice adapter | Stream, interruptions, cancellation and isolation | No |
| Local Claude, Codex, OpenCode or Antigravity CLI | Wasm translator plus a verified program recipe | Shared harness suite, local build and all declared capabilities | Yes |

The server derives this requirement from validated contracts and the chosen execution path. A manifest flag cannot exempt native execution. A newly introduced capability that the host does not understand is unavailable. Voice, AI, streaming and HTTP alone never imply a container. A future data-only theme or OpenUI package needs an explicit schema and runtime contract before installation. A registry may store arbitrary bytes, but WordPerch accepts only supported types.

On a server without Podman, browsing, updating, testing and using ordinary plugins must still work. A local harness shows its specific prerequisite. A deployment without a working sandbox cannot launch the executable as a host process.

## 05 · Release and catalog contract

Keep the existing Wasm layout, signed catalog v1, signed block list and agent recipe v1 for compatible clients. Add a separate **release descriptor** for newer clients. This is a small signed document identifying one exact installable combination. It prevents three independently updated tags from selecting a combination no one tested.

| Object | Authority and purpose |
|---|---|
| Wasm package | Existing CNCF Wasm OCI layout. Record both the OCI manifest digest and the raw Wasm SHA-256. The shelf uses the latter. |
| Recipe | Optional pinned `application/vnd.wordperch.agent.recipe.v1+json` where supported. A plugin with embedded `supply` binds its normalized program definition to the signed plugin. |
| Qualification suite | Optional plugin-authored declarative scenarios and synthetic fixtures. The trusted runner determines required checks. |
| Release descriptor | Proposed `application/vnd.wordperch.plugin.release.v1+json`. Includes repository identity, plugin ID and version, release revision, API range, minimum host, package references, execution requirements, tested platform inputs and suite digest. |
| Evidence | Signed [in-toto statements](https://github.com/in-toto/attestation/blob/main/spec/v1/statement.md) referencing the immutable release descriptor digest. Record the verifier, policy, runner and per-platform outcomes. |
| Channel catalog | Signed, versioned snapshot selecting release digests, evidence digests and presentation metadata. Publish only after every referenced artifact can be fetched and verified. |

Avoid a signing cycle. First finalize the descriptor, then attest to its digest, then select both in the catalog. Never embed the resulting evidence digest back into its own subject. Use separate verification paths for artifact signatures and test attestations. The current signature checker does not establish that tests passed.

### One concrete release

Suppose a publisher keeps its translator at `1.4.0` and updates a separate program recipe from `3.2.0` to `3.2.1`. Keep the original plugin digest, issue a new recipe and release revision, qualify the exact pair and change only the beta selection. Stable remains on the last working pair. If program pins live inside `supply`, changing them changes the Wasm package and requires a new plugin version. Reject a new digest for an existing plugin ID and version.

Keep `supply` working through migration. Normalize both sources into one host execution plan. A program may have one authoritative definition. A future external recipe for a third-party plugin must be constrained by its signed manifest, the owner-approved scope and host limits. Publishing a recipe cannot grant a new host, launch mode or tool.

### Example addresses

```text
ghcr.io/stevenbuglione/wordperch-plugins/catalog:stable-v2
ghcr.io/stevenbuglione/wordperch-plugins/packages/wikipedia:1.0.0
ghcr.io/stevenbuglione/wordperch-plugins/releases/wikipedia:1.0.0-r1
registry.example.org/school/catalog:stable-v2
```

These are illustrative paths. Only discovery follows mutable tags. All downloads use pinned digests. Use a separately versioned catalog media type and tag when evidence or atomic program requirements become mandatory. Legacy clients must never silently ignore a required field. Keep a compatible v1 channel limited to safe entries. Test a client that only knows v1.

## 06 · Developer and release workflow

Extend `wordperch-plugin`. Keep the existing `new`, `test`, `pack`, `check` and `catalog` commands. The following **proposed** interface makes the same workflow available to first-party and private maintainers.

```sh
wordperch-plugin repo init school-tools
cd school-tools
wordperch-plugin new assistant school-reference
wordperch-plugin test plugins/school-reference
wordperch-plugin repo validate
wordperch-plugin release prepare school-reference
wordperch-plugin release qualify school-reference --offline
wordperch-plugin repo publish --channel beta --dry-run
wordperch-plugin repo promote school-reference --from beta --to stable --dry-run
```

The repository initializer should configure a pinned SDK and project folder. The proposed `new` invocation detects that layout. Any real publish requires an explicit destination, an approved release selection and a separate credential. A private operator can run the entire process on their own machine.

1. **Review source.** A pull request includes source, the plugin manifest, listing copy and tests. Review ownership changes and new permissions separately. A contributor's build can run compiler extensions and build scripts, so run it in a disposable isolated worker with no registry writes, signing keys or real profiles.
2. **Build once.** Resolve the locked SDK and dependencies. Test the affected crates, build the component, inspect the packed bytes and validate the listing. Rebuild in a second clean environment to verify reproducibility for an official release. Keep provenance and digest records.
3. **Stage by digest.** A trusted process uploads the candidate to a restricted staging location or local OCI layout. Verify the bytes after transfer. A staged candidate is invisible to stable installations.
4. **Qualify.** A trusted runner selects mandatory suites from the effective capabilities. The publisher can add scenarios. The runner signs evidence for exactly what passed. A failed or missing requirement prevents promotion.
5. **Promote.** Review the channel lock diff. Copy the tested bytes, verify signatures and evidence at the destination, publish the signed catalog last, then update trusted channel metadata. Serialize promotions and reject stale lock revisions. Never rebuild during promotion.
6. **Rehearse recovery.** Keep the prior catalog and all referenced artifacts available. Exclude stable, supported and rollback digests and their signatures from garbage collection. For a bad release, issue a newer signed catalog revision withdrawing it, and use the block list when execution must stop.

Use the CLI from local or privately operated workers. Preserve the existing Release Please-only policy on the core repository. No additional GitHub Actions, schedules or publishing credentials are implied by this design. Generate releases from explicit per-plugin versions. Let the core server continue its own release process.

## 07 · Program qualification and local builds

A plugin author declares vendor-specific protocol fixtures and expected behavior. The host supplies mandatory checks, fixture isolation, resource ceilings and the final verdict. Authors cannot omit a required scenario, grant themselves an exception, substitute a successful process exit for a required observation, or run arbitrary test scripts on an installation.

| Stage | Runs where | Required evidence |
|---|---|---|
| Author tests | Isolated development worker | SDK contract, recorded synthetic message sequences, expected translations and failures |
| Package qualification | Trusted worker with the supported WordPerch host | Actual packed component, permissions, limits, storage, cancellation, error handling and compatibility against supported host releases |
| Native qualification | Disposable rootless Podman store on each advertised architecture | Exact program against a stand-in service, login cancellation, model list, streaming, tools, isolation and declared voice behavior |
| Live qualification | Separately approved manual lab when required | Vendor behavior and entitlement for the specified task and distribution. No private payloads in published results |
| Install check | Owner's server, using a disposable profile | Verify package and evidence, build locally if needed, run bounded offline checks through the actual translator, then activate |

### Catching an upstream break

A scheduled private worker checks approved vendor release metadata. A newly discovered release opens a candidate change with origin, version, hashes, terms diff and platform availability. Vendor download approval is separate. Discovery never promotes an update or silently changes an installed version. Owner-supplied files remain supported where downloading is unavailable.

For example, a CLI may still print its version while changing a model list from a list to an object. Run the current translator against the actual candidate binary with a controlled service response. Require a recognized model, a streamed response, a cancellation and a refused unsafe tool request. Compare to the same assertions on the prior working combination. If model discovery fails, retain stable, give the maintainer a sanitized reproduction and rerun after the translator fix. A canned transcript alone cannot prove that a new binary still speaks the expected protocol.

Failures, timeouts, skipped required scenarios and unsupported architectures are different outcomes. Only a pass counts. Mark a platform unavailable explicitly or wait for its native runner. A voice-capable harness must also pass synthetic duplex audio, interruption, reconnect and Stop. No real accounts in automated tests. A passing stand-in test alone cannot qualify a live service.

### Local image lifecycle

Publish signed instructions and allowed input hashes. Keep completed harness images and proprietary program files out of public and private plugin registries. Do not accept publisher Containerfiles, arbitrary commands, native post-install hooks or custom Podman flags. After the owner accepts the vendor's terms, fetch authorized vendor inputs on that server, verify each checksum, extract only declared files and generate the restricted build context in core. Build locally with no implicit pulls and no arbitrary build steps.

Cache the image using the input hashes, target architecture, helpers and builder policy. Bind activation to the exact tested plugin, recipe and local image identity. Changing an input invalidates the corresponding evidence or local check. Validate the installed build on launch. Never launch a harness directly on the host. Reuse existing per-reader sign-in volumes only on activation, never for qualification.

## 08 · Trust, independent hosting and private access

Use [GHCR](https://docs.github.com/en/packages/working-with-a-github-packages-registry/working-with-the-container-registry) for an official public pilot and [Zot](https://zotregistry.dev/articles/authn-authz/) for a private reference deployment. Keep OCI as the boundary. [ORAS documents both registries](https://oras.land/docs/compatible_oci_registries/). Confirm their behavior with WordPerch before claiming compatibility. Qualify Forgejo, GitLab and Harbor with the same tests on demand.

**Separate three authorities.** The publisher signs bytes. The qualification service signs observed outcomes. The curator selects releases for a channel. A repository trusted by an administrator is still distinct from a WordPerch review. A mirror retains provenance without acquiring authority to issue official releases.

- An administrator adds a catalog address in Plugins, verifies the expected publisher fingerprint through an independent channel, and chooses a channel. A link or QR may prefill public data. Never place a secret in it.
- For private catalogs the server accepts a dedicated pull-only credential or supported token. Store only a vault reference in registry state. Bind it to the exact origin and approved repository paths. Authorize token issuers explicitly. Never forward credentials to unrelated redirects, plugins, Flutter clients, logs or exported diagnostics. A private CA is scoped to its registry. Retain TLS verification.
- Apply the same authorization policy to catalogs, release metadata, signatures, recipes, qualification results and block lists. Validate every referenced path before fetching. Support credential rotation without changing publisher identity or installed plugin data.
- The official channel starts with a trusted root delivered in core. Use [The Update Framework](https://theupdateframework.github.io/specification/latest/) for expiring, versioned channel selections and key rotation before enabling unattended official updates. Its signed target pins the catalog digest. Prove update metadata hosting and client support separately. Keep manually managed repositories usable without a central WordPerch service.
- Keep official and publisher-specific revocations separate. Reject stale or equivocal metadata, and never activate a known-blocked version, including through rollback. Expired or unreachable metadata suspends new installations and promotions. Preserve last-known-good operation subject to the last trusted block list. Show when revocation information is stale.

A school can maintain only its own catalog on a private network, use its own keys and disable external discovery. A fully disconnected environment can mirror redistributable artifacts and supply approved local program files. Vendor-backed functionality that requires online service access remains dependent on that service.

## 09 · Marketplace, upgrades and recovery

Give administrators one Plugins page, one item per installed plugin, and a secondary Manage repositories page. Display source, review status, required data access and optional program size before approval. Refresh registries in bounded background tasks and show the last verified catalog with a timestamp. One slow or unauthorized source must not hold up the marketplace. The reader sees only eligible features and their existing per-reader controls. Keep the distribution-specific restrictions on [store builds](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/docs/v2.0/platform/store-compliance.md).

### Resolution rules

1. Preserve installed plugin IDs, reader data and current origin. Reserve the shipped official IDs even when a shelf item is hidden. Keep rollout flags, including Antigravity's opt-in.
2. Treat an approved official remote release and a verified bundled snapshot as two delivery routes for the same official plugin. Allow a newer eligible official release to replace a shelf copy. A missing registry cannot cause an implicit downgrade.
3. An independent repository never takes over another publisher's ID. Show a conflict before installation. Use unique publisher-qualified IDs for new community packages. Bind an installed source to publisher authority and package ID rather than a mutable hostname alone. Require an explicit, verified migration for a source change.
4. Resolve versions using a tested semantic version comparator, host compatibility, channel, block lists and prior rollback decisions. Recheck the signed package's real requirements against the listing. Show permission, recipient, terms, program and payer changes explicitly.
5. Bind approval to the reviewed release digest and material changes. A catalog refresh between review and Install requires revalidation. Existing API clients keep their existing contract. New operations requiring stronger consent must fail safely on older clients.

### Activation and rollback

Use a durable operation record with stages for resolution, consent, download, validation, optional local build, qualification, waiting for idle, activation and completion. Cancellation before activation discards candidate state. An interrupted operation reconciles after restart. Candidate failures leave the working version intact.

Stage package bytes and images outside the active installation. Wait for in-flight use to finish, checkpoint affected plugin state, then commit one active release pointer and its permissions together. Use a recovery journal for filesystem and Podman operations outside the database transaction. Never claim atomicity across those services. On first-install failure, show Retry or Remove without exposing a half-ready connector.

Keep the previous verified combination and approvals for Go back. A migration must be backward-compatible or provide a tested recovery path that preserves subsequent reader changes. Refuse unattended updates with irreversible data or profile changes. Do not restore a whole household database to undo a single plugin. A rollback should not be undone by the next update check.

Record the installed release, origin, digests and permissions in recovery metadata. Test restore with only the pinned shelf, with an additional private registry and with a registry no longer reachable. Preserve unavailable plugin data, identify missing packages and prompt for reconnection. Never restore a vendor executable or sign-in credential from a public artifact.

## 10 · Changes in the main application

Findings at the reviewed commit are based on source inspection and reading the packed manifests. The following changes are proposed.

| Current dependency or gap | Change and proof |
|---|---|
| [Registry](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/crates/plugins/src/registry.rs#L31) uses 2.0, [runtime](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/crates/plugins/src/manifest.rs#L33-L34) supports 2.8 | Derive one host API level. Run all 11 real packages through catalog generation, browse, compatibility and install checks. Reject incompatible min and max ranges. |
| [Live OCI fixture](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/tests/integration/plugin_registry.py) assumes Open Library 2.0.0 and 2.0.1 while its packaged version is 2.1.0 | Use an independently versioned synthetic upgrade pair and a separate test of current real packages. |
| [Shelf selection and registry listings](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/crates/plugins/src/market/items.rs) hide same-ID offers and give new registry items generic presentation | Add a provenance-aware resolver, signed listing metadata, program requirements and a single activation path for shelf and registry. |
| [OCI client](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/crates/artifacts/src/registry.rs) pulls anonymously | Add scoped credential resolution through the owner vault, tracking token issuers, redirects and expiry. Extend the existing transport shared by recipes and plugins. |
| [Recipe qualification](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/tools/release/agent-recipe) names three programs. [Plugin-supplied image check](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/crates/providers/src/plugged/image.rs) checks version output | Add contract-driven scenario selection and signed per-platform results. Require a real translated request with stand-ins before activating a candidate. |
| [Nix packaging](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/flake.nix), [reviewed hashes](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/crates/plugins/src/reviewed.rs) and [shelf metadata](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/crates/plugins/src/shelf.rs) depend on local source layout | Introduce a reviewed `shelf.lock` and content-addressed snapshot. Prefetch it explicitly for offline builds. Generate reviewed hashes from the reviewed lock, never from an untrusted directory. Separate test fixture hashes. |
| [Testkit voice](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/crates/testkit/src/voice.rs) imports plugin code. [Architecture checks](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/crates/architecture/tests/installed_plugins.rs) expect local folders | Replace implementation imports with independent fixtures or SDK contracts. Retain tests preventing embedded execution and verify the external lock instead of removing coverage. |

Follow the [Rust domain rules](https://github.com/StevenBuglione/wordperch/blob/89bc06cb5/docs/contributing/rust-architecture.md). Keep OCI transport in `artifacts`, program assembly in `agents`, plugin selection and persistence in `plugins` behind `plugins-api`, credentials behind existing vault contracts, HTTP in adapters and wiring in `server`. Keep SQL in its owning domain. Use additive migrations and preserve old records. Keep policy in the server and build the admin UI once in Flutter with Studio using synthetic data.

## 11 · Cutover sequence

| Gate | Deliverable | Exit condition |
|---|---|---|
| 1 · Baseline | Registry compatibility, synthetic OCI pair, packaged inventory and origin tests | All 11 supported minimums pass the version check. Negative fixtures still fail correctly. |
| 2 · Standalone author | Pinned SDK, CLI, template and test host | An empty directory can produce a valid plugin using only the SDK bundle. No adjacent WordPerch checkout or Podman. |
| 3 · First independent release | Synthetic community sample and a shadow build of Wikipedia, in a disposable local registry | Match the current shelf package or explain the byte difference and issue a fresh version. Install an update, reject impersonation and roll back with zero state loss. |
| 4 · Private hosting | Authenticated Zot pilot, offline shelf, custom root and cache | Pull with a restricted credential. Rotate and revoke it. Restore without a live registry. No credential reaches another origin. |
| 5 · Managed program | Fictional harness with synthetic CLI and fake vendor. Generic qualification, evidence and local build | An unchanged version string with a broken protocol fails. A repaired pair passes. No image or vendor binary enters the catalog. |
| 6 · Marketplace | Pre-install disclosures, progress, consent, private sources and recovery UI | Confirm all 12 Studio layouts, remote focus and accessibility. Store builds retain their restrictions. |
| 7 · Trust and release | Independent release and verifier keys, signed block list, rehearsed key rotation, freshness and rollback | Clean staging pull by digest from each claimed registry, including signatures. No promotion of partial or expired results. |
| 8 · Move source | Migrate one owner per plugin, preserving IDs and settings | Offline and upgraded servers work from the lock. Both repositories build from clean checkouts. No unresolved path dependency. |

**Migration order.** Start with Wikipedia, then Open Library. Follow with music files, S3 backup, remote voice, Stump and Kavita after their individual data and recovery rehearsals. Move the three existing recipe-based harnesses and the embedded-supply Antigravity harness last. Preserve vendor-specific restrictions and default visibility. Keep the old source authoritative during shadow builds. Freeze a plugin briefly at cutover, move its source history, pin its accepted release in core and retire its old build path in the same coordinated change. Never maintain two live copies.

## 12 · Acceptance checklist

The [verification record](verification.md) maps the design to the shipped code and the local checks. Hosted qualification has moved to [#406](https://github.com/StevenBuglione/wordperch/issues/406). The checks below separate implementation from production signing, hardware support and provider availability.

- [x] A new author can scaffold, test, pack, sign and install from a separate repository using documented release tools. No access to official publishing credentials.
- [x] With Podman absent, all seven current non-harness packages pass their applicable synthetic tests and no container process or socket is touched. A native harness explains the missing prerequisite.
- [x] The developer and admin paths work with a local disposable Distribution registry, authenticated Zot and a separate loopback mirror. Verify signature discovery, missing evidence, tag changes, unauthorized scopes and registry garbage collection.
- [x] A fresh install can use the offline shelf without Git or network access. A migrated server retains grants, settings, reader choices, notes, checkpoints, library access and sign-in identity. Test recovery from a real backup format using synthetic state.
- [x] A community catalog cannot impersonate a bundled ID or replace an installed origin. Exercise source removal, mirror failover, key rollover and a blocked rollback.
- [x] A stale approval, modified permission, digest mismatch, unsigned recipe, unsupported API, stale evidence, missing platform or unapproved terms stops activation.
- [x] Kill the process at every durable stage. Verify that resuming or cancelling leaves one coherent active release and no silent second installation.
- [x] Qualify both a recipe-only update and a translator-only update. Deliberately break model discovery, cancellation and voice interruption. Verify the previous working pair survives.
- [ ] Test each advertised architecture on its native runner. Record host commit, SDK, plugin, recipe, helper, platform, tests and evidence digests. Keep hardware and provider limitations explicit.
- [x] Rehearse a private catalog without public network access. Rebuild a clean offline shelf from prefetched pinned inputs. Test clock expiry, registry downtime and independent signing-key recovery.
- [x] Run the relevant project gates in batches. Include `tools/dev/rust-gate` for core Rust changes and `tools/dev/flutter-review check` plus `tools/dev/flutter-review build` for Flutter work. Keep live installation, public publication and vendor qualification separate.

### Production qualification

The native runner item applies before publishing any native selection. No architecture has been advertised on a production channel. The checks here used Linux x86-64 and synthetic programs. ARM64 and live account tests remain unqualified.

### Tracking

Extend [#307](https://github.com/StevenBuglione/wordperch/issues/307) for OCI distribution and program qualification, [#308](https://github.com/StevenBuglione/wordperch/issues/308) and [#309](https://github.com/StevenBuglione/wordperch/issues/309) for the standalone SDK, [#310](https://github.com/StevenBuglione/wordperch/issues/310) for the harness contract and [#316](https://github.com/StevenBuglione/wordperch/issues/316) for the marketplace. Track independent repository cutover and registry interoperability as a linked delivery checklist. See the [phase checklist](../README.md).

**First sign-off.** Demonstrate a cold install, an independent update and a working rollback of Wikipedia on a machine without Podman, then repeat from a private registry with official infrastructure unavailable. Require the fictional harness failure rehearsal before moving any actual local program integration.
