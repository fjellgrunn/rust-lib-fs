# Fjell lib-fs for Rust playbooks

## Change the component

1. Use an empty temporary directory. Write entry zero and reopen it from a second store.
2. Race different creates at the same key. Verify exactly one winner and read its complete value.
3. Replace conditionally and try the old snapshot again. Verify both stale replace and stale delete fail.
4. Deliberately put a different account's Item in the test file. Ensure the reader rejects it.
5. Compare the sharded path and contents with the other language port. Keep fixture files outside production.

## Verify in isolation

Use a clean checkout with Rust 1.89+ and Git. The following commands exercise this package.

```sh
cargo test --locked --all-features
cargo fmt --check
cargo clippy --locked --all-features --all-targets -- -D warnings
cargo test --locked --all-features
cargo package --locked --list
```

## Check downstream compatibility

Pin the new commit in a disposable checkout of the [Rust integration repository](https://github.com/fjellgrunn/rust).
Update each intervening dependent in order so all callers use one copy of each typed contract.
Re-run the account and storage exercises and compare the output with the
[shared fixture](https://github.com/fjellgrunn/graph-api/blob/main/fixtures/items.json).
Read the [cross-language playbook](https://getfjell.com/agents.html#exchange) before
changing identity, wire data or ordering. Preserve the last known working references
until downstream verification finishes. Restore those references if it fails.
