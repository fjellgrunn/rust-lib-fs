[![Fjell File System · Rust. Store Items in files.](https://raw.githubusercontent.com/fjellgrunn/.github/852d51c72c2be6148576036a765d66b113c54f45/art/rust-lib-fs.jpg)](https://getfjell.com/lib-fs.html?language=rust)

[Field guide](https://getfjell.com/lib-fs.html?language=rust) · [Diagram](https://getfjell.com/diagrams.html?language=rust#flow-lib-fs) · [Connections](https://getfjell.com/architecture.html?language=rust#part-lib-fs) · [Playbook](https://github.com/fjellgrunn/rust-lib-fs/blob/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd/docs/playbooks.md) · [For agents](https://getfjell.com/agents.html)

# Fjell lib-fs for Rust

> Persist Items as files. Create entry `0` twice under one parent, then under another. Only the second write under the first parent should fail.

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
