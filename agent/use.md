# Filesystem in Rust · fjell-lib-fs 0.1.0-alpha.1

A file name is a physical representation of an address. The first writer's content and full parent path must survive both restart and retry.

## Check the fit

A transient computation with no reopen requirement can use the in-memory store.

Test on the filesystem and process model you intend to use. Cross-process locking, crash recovery and network mounts require separate evidence.

## Locate the implementation

Use Cargo.lock and cargo metadata to locate the selected crate source. Check the Git revision and active features, including transitive features. The expected entry in the distributed project is `AGENTS.md`. If an older artifact has no guide, compare the version and revision with the [reference checkout](https://github.com/fjellgrunn/rust-lib-fs/tree/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd). Use the matching guide as an external reference.

This source preview uses pinned Git revisions. Check the exact commit before relying on an API or feature.

## Start with the public surface

`FileStore`, `save_snapshot`

Construct stores over a temporary directory. Import Store for create and conditional changes. Reopen between attempts and exercise independent creators before drawing conclusions about file collisions.

Find the relevant definitions in [the source map](api.md). Inspect [the source example or test](https://github.com/fjellgrunn/rust-lib-fs/blob/4c1dc8e8f7fbb4944d07d4904f067c4853ce59cd/tests/contract.rs) for concrete argument shapes. Confirm imports with the package's own exports. Avoid paths inside an implementation just because an example can reach them from its source checkout.

## Ask for a bounded change

Create two entries numbered 0 under different owners in a fresh temporary directory. Reopen the store and verify both contents.

Keep application policy separate from what a library demonstrates. The two locations remain distinct after reopen and A's original value is readable. Confirm the counterexample in [the verification guide](verify.md) before enabling the change.

## Give the agent a starting point

In a project-aware coding tool such as Claude Code, point to the exact installed directory. In ChatGPT, share the contract file, public declarations or cited test, and a small synthetic input. Omit customer data and credentials. Without a runner, ask for a test and label its result as predicted.

> Read the installed fjell-lib-fs manifest and FJELL_AGENT.json or the attached copies. State the revision and one reason to skip this dependency. Create two entries numbered 0 under different owners in a fresh temporary directory. Reopen the store and verify both contents. First propose a failing check. Race two creates for the same address with different amounts. Require a single winner and an unchanged winner on a subsequent duplicate. Use only synthetic data. Ask before any external write or new service. Separate predictions from tests you actually ran. Report a directory-relative layout, the two results and the read after reopening. Discard only the test directory.

[Read the machine contract](../FJELL_AGENT.json) · [Open the workflow](SKILL.md)
