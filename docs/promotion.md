# Local channel qualification

The collection contains source. A release comprises an immutable WebAssembly component, a release descriptor and independent evidence for every platform. An adapter for a native program also pins a declarative recipe and may pin a transcript suite. The release never distributes an agent image. A channel is a signed selection of those objects. A release, verifier or curator key alone cannot authorize an installation.

## Rehearsal

Run the following on a development machine with Distribution, ORAS, cosign, wkg and the [WordPerch development tools](https://github.com/StevenBuglione/wordperch/blob/main/docs/contributing/rust.md). Use an up-to-date core checkout. The private example uses a separate local Zot installation, a disposable CA and temporary pull grants.

```bash
collection=$PWD
cd "$WORDPERCH_CHECKOUT"
WORDPERCH_PROMOTE="$collection/tools/promote" python3 tests/integration/plugin_registry.py
python3 tests/integration/plugin_private.py
```

The first check signs a synthetic channel, copies the digest closure to a second local registry and verifies it there with the actual host. It also attempts a backward move, removes a proof on the mirror, checks refusal and repairs the same revision. The private check exercises server-side access controls and a separate signed selection. Both checks use disposable identities, test evidence and synthetic interactions. None qualifies an account or vendor program.

## Operator procedure

1. Keep the publisher key, verification key and channel key under separate control. An owner pins each public key independently. During rollover, distribute the new public key alongside its predecessor, prove the new signatures work, then withdraw the retired key. Revocations and blocking take priority over an upgrade. Never sign a candidate from a contributor’s automation.
2. Produce a descriptor with `wordperch-plugin release prepare`, check the exact component with `release check` and obtain the qualification statement from the independent runner. Retain each successful runner identity, policy, tool digests and expiry. A synthetic statement is only suitable for this rehearsal.
3. Review the channel digest and trust input separately. The JSON policy contains namespace, channel, minimumSerial, maximumAge in seconds, publishers, verifiers and curators as PEM arrays, SHA-256 fingerprints for host, sdk, policy and runner, and targets. Each target has plugin and platform. Native targets additionally pin helpers. See the exact fixture in the core integration script. Supply every plugin and platform exactly once.
4. Keep the checkpoint on persistent storage, one per channel. Advance under a single writer. An interrupted tag update can be repeated with the same checkpoint. Retain the object tags and signatures for the current and previous known good revisions. Rehearse recovery before allowing garbage collection.

```bash
tools/promote --host "$WORDPERCH_CHECKOUT" --source "127.0.0.1:$FROM" \
  --mirror "127.0.0.1:$TO" --repository example/selection --tag beta \
  --digest "$REVIEWED_DIGEST" --policy "$TRUST_FILE" --record "$CHECKPOINT"
```

The tool only accepts loopback endpoints. It verifies the selected source, copies each pinned manifest and its referrers, verifies the destination at a retention tag, checkpoints the exact graph, changes the visible tag and checks it again. Missing or invalid evidence fails the checks. The host's local installed versions and pinned shelf remain available during registry outages. No hosted push, production key, account qualification or release is part of this procedure. Hosted qualification has a separate [tracking issue](https://github.com/StevenBuglione/wordperch/issues/406).
