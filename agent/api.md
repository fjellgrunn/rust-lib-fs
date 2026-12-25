# Source map · fjell-lib-fs 0.1.0-alpha.1

Check `fjell-lib-fs` in Cargo.lock. The default crate name in source is `fjell_lib_fs`. Check for a local dependency rename in Cargo.toml.

## Start here

- [`FileStore`](https://github.com/fjellgrunn/rust-lib-fs/blob/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd/src/lib.rs#L30) · declaration
- [`save_snapshot`](https://github.com/fjellgrunn/rust-lib-fs/blob/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd/src/lib.rs#L12) · declaration

Construct stores over a temporary directory. Import Store for create and conditional changes. Reopen between attempts and exercise independent creators before drawing conclusions about file collisions.

Use these anchors to inspect the declarations and the relevant examples in a single revision. A file path is a reference for reading source. It does not grant a supported deep import. Confirm argument and return types before editing the caller.

## Read a check before implementing

- [`portable_files_and_collision`](https://github.com/fjellgrunn/rust-lib-fs/blob/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd/tests/contract.rs#L40)
- [`concurrent_creates_keep_one_winner`](https://github.com/fjellgrunn/rust-lib-fs/blob/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd/tests/contract.rs#L56)
- [`shared_path_and_reopen`](https://github.com/fjellgrunn/rust-lib-fs/blob/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd/tests/contract.rs#L82)

The [reference file](https://github.com/fjellgrunn/rust-lib-fs/blob/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd/tests/contract.rs) comes from `4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd`. Its SHA-256 is `3ecf2b0f9c443cd690d697c33b3bba0a5071b0e791baac4138a7ee2a6e4f07c0`. Compare the complete file at that commit with the recorded bytes if there is a version discrepancy.

## Catch the wrong result

Race two creates for the same address with different amounts. Require a single winner and an unchanged winner on a subsequent duplicate.

[Run the source checks](verify.md) · [Plan an integration](use.md)
