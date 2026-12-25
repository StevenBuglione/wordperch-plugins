# Security

Report a suspected vulnerability privately to the maintainer using GitHub's private reporting flow when available. Avoid public reports containing private data, credentials, exploit details or unredacted logs.

Build contributions in isolated workers without real user profiles, signing keys or registry write access. Use only synthetic input for automated checks. Keep release authority separate from build workers. Never accept a publisher-supplied Containerfile or run native agent programs directly on the host. Only approved inputs may enter a local sandbox build. See the [trust and recovery plan](docs/implementation.md).
