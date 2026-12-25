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
