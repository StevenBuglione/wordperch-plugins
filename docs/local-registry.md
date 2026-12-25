# Rehearse a private catalog locally

Use a disposable machine account with no existing registry credentials. The commands below use Distribution 3, wkg, ORAS, cosign 3 and the standalone WordPerch CLI. The registry listens only on loopback. Keep this terminal open during the rehearsal. Removing the temporary directory ends access to the test keys. Do not use this signing configuration for a public release.

From the plugin checkout, import the pinned SDK with `tools/sdk`. Then run the following in Bash with the tools installed. Use an unused local port.

```bash
set -eu
cli=$(nix build --offline --no-link --print-out-paths .#cli)/bin/wordperch-plugin
sample=$(nix build --offline --no-link --print-out-paths .#sample)/sample-provider.wasm
work=$(mktemp -d)
export HOME=$work DOCKER_CONFIG=$work/docker COSIGN_PASSWORD=
mkdir -m 700 "$DOCKER_CONFIG"
cd "$work"
host=127.0.0.1:$(python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1",0)); print(s.getsockname()[1])')
cat >registry.yml <<EOF
version: 0.1
log:
  level: error
http:
  addr: $host
storage:
  filesystem:
    rootdirectory: $work/registry
EOF
registry serve registry.yml >registry.log 2>&1 &
server=$!
trap 'kill "$server" 2>/dev/null || true' EXIT
curl --fail --retry 10 --retry-connrefused "http://$host/v2/"
kill -0 "$server"
cosign generate-key-pair --output-key-prefix publisher
cosign signing-config create --out offline.json
sign_wordperch_sample() {
  cosign sign --yes --key publisher.key --signing-config offline.json \
    --allow-http-registry "$host/$1@$2"
}
repo=school/packages/sample-provider
wkg oci push --insecure "$host" "$host/$repo:test" "$sample"
digest=$(oras resolve --plain-http "$host/$repo:test")
sign_wordperch_sample "$repo" "$digest"
"$cli" catalog School catalog.json --publisher School "$repo@$digest=$sample"
type=application/vnd.wordperch.plugin.catalog.v1+json
oras push --plain-http --artifact-type "$type" "$host/school/catalog:local" "catalog.json:$type"
sign_wordperch_sample school/catalog "$(oras resolve --plain-http "$host/school/catalog:local")"
```

This demonstrates the compatible v1 catalog format. Only the sealed server tests enable HTTP loopback. To install in a normal server, use a TLS registry and configure trust in the signed catalog with the publisher's **public** key. Never enter a signing key as a pull credential. Give each reader installation a dedicated read-only account. Retain the old signed version in the registry for recovery.

When finished, terminate just this registry and discard the synthetic data.

```bash
kill "$server"
wait "$server" || true
trap - EXIT
cd /
rm -r -- "$work"
```

The [core rehearsals](https://github.com/StevenBuglione/wordperch/tree/main/tests/integration) run a full install and update against local Distribution and a separate authenticated pull with a temporary CA against Zot. The v2 channel rehearsal requires three separate test key pairs. Publishing the small v1 example does not qualify a managed program or grant official review.
