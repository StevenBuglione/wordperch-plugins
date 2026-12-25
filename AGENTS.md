# Working on WordPerch plugins

Follow [Contributing](CONTRIBUTING.md) and [Security](SECURITY.md). Use the core WordPerch checkout's tools/dev/board and its issue worktrees to coordinate the two repositories. Use a separate local plugin branch and worktree per issue. Review staged changes, run relevant isolated checks, check git diff --cached --check, commit using Conventional Commits and push the task branch unless the owner requests local work. Verify the remote commit. Never bypass hooks.

Use pinned SDK inputs. Keep runtime policy and database changes in core. Rust, Dart, Kotlin and Swift code contains no comments or doc attributes. Document reasoning in docs. No real accounts or private content in tests. Never execute a harness outside a managed isolated sandbox. Live vendor qualification requires separate authorization. Keep releases, signing, uploads and household changes separate.
