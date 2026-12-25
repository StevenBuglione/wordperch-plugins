# Contributing

Coordinate changes through the [WordPerch board](https://github.com/users/StevenBuglione/projects/1) and link the relevant issue in your pull request. Use a separate branch for each change. Install Lefthook 2.1+ and Python 3, then run `./tools/dev/setup-hooks` once per clone. Use Conventional Commits such as `fix(wikipedia): preserve publication years`.

Keep each plugin independently versioned. Preserve existing IDs and storage formats. Include synthetic examples, tests for failure cases, and the exact commands and results in your pull request. Explain changes to permissions, licensing, upstream terms and data recipients. Keep rationale in documentation and tests. Rust source follows the [WordPerch conventions](https://github.com/StevenBuglione/wordperch/blob/main/docs/contributing/rust-architecture.md) and contains no comments.

Keep compiled packages outside Git. A reviewed merge grants no permission to sign, publish, spend credits, use an account or deploy. See [Security](SECURITY.md).
