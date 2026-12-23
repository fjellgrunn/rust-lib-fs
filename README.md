# Fjell lib-fs for Rust

**Source preview · Rust 1.89+ · Apache-2.0**

Local JSON files with typed sharding, exclusive creates and cooperative writer locks.

Hash the UTF-8 key token with SHA-256. The first two hex digits select a shard
and the full digest names a JSON file. Reads verify the key inside the file.
All writers must share the directory lock. Use a trusted private POSIX directory
supporting advisory locks, atomic replacement and hard links. This layout is shared
between the Python and Rust previews. Existing TypeScript file trees require explicit import.

## Try this checkout

```sh
cargo test --locked --all-features
```

Open `FileStore::new(folder)?`. With the Store and Reader traits in scope, call
`create(&item)?` and `get(item.key())?`. Use `save_snapshot(path, &items)?` for a create-only export.

## Component boundary

- Cargo crate `fjell-lib-fs` exposes `fjell_lib_fs`. See the [implementation](src/lib.rs) and [contract tests](tests).
- Related Fjell dependencies in this language — [types](https://github.com/fjellgrunn/rust-types) · [core](https://github.com/fjellgrunn/rust-core) · [validation](https://github.com/fjellgrunn/rust-validation)
- The [component guide](https://getfjell.com/lib-fs.html) compares roles across languages. The [Rust integration repository](https://github.com/fjellgrunn/rust) assembles the components.
- Use the checkout with Git available. Source dependencies, when present, use reviewed Git revisions. This preview has no package-registry release.

[Agent instructions](AGENTS.md) · [Playbooks](docs/playbooks.md) · [Implementation status](https://getfjell.com/languages.html#row-lib-fs)
