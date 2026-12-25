# Checking a native adapter

A developer can run this check before proposing a new program version. Use a trusted WordPerch checkout containing the qualification worker. Keep the worker and the publisher's source separate. The operator chooses the checkout. A plugin cannot select or change the worker.

```bash
tools/qualify --host "$WORDPERCH" \
  --component "$WORDPERCH/plugins/shelf/wordperch-codex.wasm" \
  --suite scenarios/wordperch-codex.json
```

The worker rechecks both hashes in a sealed test home and feeds synthetic messages into the compiled WebAssembly component. A fresh sandbox handles each scenario. No host imports, vendor programs, real profiles, sign-ins, signing keys or registry credentials are needed. A changed response, additional event, incorrect ordering, excessive output, unsupported input or timeout fails the run. A successful run identifies the suite and component by digest. This is one stage of qualification. It cannot grant a native platform pass.

Use the [example](../scenarios/wordperch-codex.json) as a starting point. A suite is at most 256 KiB with 1–16 uniquely named scenarios. Each opens an account, models, model-cache, task or conversation operation, asserts the exact list of initial events and replays up to 64 steps. A step sends a synthetic line, text, process exit, audio sample, interrupt or stop and compares all outputs in order. An empty expectation asserts silence. The suite cannot contain commands, downloads, executable hooks, environment variables, Podman flags or publisher-chosen limits. Use invented names and samples only.

## Reviewing a program change

1. Check the candidate against the operator's discovery policy. Pinned is the default. A revision may change the recipe for the same program version. Patch follows the selected major and minor. Newer allows a strictly newer version or revision. Discovery never installs a change.
2. Pin the platform, plugin, recipe and every vendor input, builder and helper. Keep program bytes in the operator's protected cache. Include only the checked recipe or embedded supply, component and optional scenario document in the release.
3. Run host contract tests and the publisher suite. Repeat on every native architecture offered. Build in a disposable local Podman store using approved inputs and an empty profile. Exercise the exact candidate against a synthetic service. Stop on any failed check. A missing architecture, untested program or inaccessible input remains unqualified.
4. Record mandatory checks for isolation, local build, login cancellation, model listing, streaming, Stop and prohibited tools. For voice include duplex, interruption and reconnect. Independent reviewers verify the evidence and its subject before approving a channel. A real service check requires the operator's separate permission.
5. On a regression, retain the previous selection and its objects, turn the failure into a synthetic transcript and rerun it after repairing the translator. Never include account files or raw vendor logs. A newly built image stays on the operator's machine.
