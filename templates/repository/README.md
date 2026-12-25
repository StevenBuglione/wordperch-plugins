# Start a private repository

Import a verified WordPerch SDK with a matching CLI. From the extracted SDK directory, run the following commands. The repository created underneath it uses the local SDK crates through relative Cargo configuration. Commit only the new repository. Keep the unmodified SDK archive for use on another machine.

```bash
wordperch-plugin repo init school-tools
cd school-tools
wordperch-plugin new library school-reference
wordperch-plugin repo validate
wordperch-plugin test --offline plugins/school-reference
```

To replace the sample with another type, run `wordperch-plugin new` for the available kinds. Set the manifest author, version and requested permissions before making a listing. Check the package itself before signing. No developer needs a signing key to test a plugin.

Store metadata in `repository.json`. Channel locks start empty. Choose your own registry namespace, select separate publisher, verifier and curator keys, and trust only the necessary package paths. Do not publish an empty list as an update to an existing production channel.
