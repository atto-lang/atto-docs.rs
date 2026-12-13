# atto-docs.rs

Rust documentation projection for AttoLang. The [CLI specification](https://github.com/atto-lang/atto-cli-spec.md) owns command contracts; [atto-help.rs](https://github.com/atto-lang/atto-help.rs) owns the initial validated registry consumer. No release or executable qualification yet.

## Candidate command

`atto-docs [--markdown]` renders the same immutable registry as atto-help, with explicit source/extension/proposal labels. Output is deterministic Markdown on stdout, with literal usage blocks. Invalid arguments or registry data return exit 2. `--help` and `--version` are standalone options. No filesystem modifications, network access, parser discovery, or launcher registration at runtime.

The Rust library is pinned to the candidate help commit 0ed6a56d49570b202086b69a72bebfa908a9c776; there is no second command registry. This transitional private Git dependency requires authorized build access. A Cargo-resolved lockfile and an independently distributable shared library are pending; do not register this component yet. Run `cargo test` in an authorized checkout to resolve dependencies and execute the projection and CLI tests; commit the generated lock only after reviewing it. No native execution claimed.

Planned: generated canonical registry from atto-cli-spec.md, structured nested options, documentation search and release-specific HTML. Preserve exact statuses and source evidence; do not silently expose proposal commands as available.
