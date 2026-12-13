# atto-docs.rs

Rust documentation projection for AttoLang. The [CLI specification](https://github.com/atto-lang/atto-cli-spec.md) owns command contracts; [atto-help.rs](https://github.com/atto-lang/atto-help.rs) owns the initial validated registry consumer. No release or executable qualification yet.

## Candidate command

`atto-docs [--markdown]` renders the same immutable registry as atto-help, with explicit source/extension/proposal labels. Output is deterministic Markdown on stdout, with literal usage blocks. Invalid arguments or registry data return exit 2. `--help` and `--version` are standalone options. No filesystem modifications, network access, parser discovery, or launcher registration at runtime.

The Rust library is pinned to the candidate help commit aa2964c7fa5f9ba055c60c618895356a355127af; there is no second command registry. This transitional private Git dependency requires authorized build access. A Cargo-resolved lockfile and an independently distributable shared library are pending; do not register this component yet. Run `cargo test` in an authorized checkout to resolve dependencies and execute the projection and CLI tests; commit the generated lock only after reviewing it. No native execution claimed.

The shared registry contains 25 entries and matches the canonical candidate blob `51dcf14c30180123cc4347c12b93f45eaf65f55b`. The 22 non-proposal rows cover the 20 explicit launcher variants plus implicit help and the venv alias at launcher main d0b687afb793dad0aebe69ed79eddb0df5551f3f. `docs`, `install`, and `workspace-plan` remain proposed launcher routes. Independent bounded model across help lookup, drift and Markdown projection: 1,023 worlds, 15,258 assertions, 66 row mutations detected. The corresponding Rust projection tests are committed but not executed. The private dependency and unresolved lockfile remain blockers; no export or release is authorized.

Planned: richer generated canonical registry from atto-cli-spec.md, structured nested options, documentation search and release-specific HTML. Preserve exact statuses and source evidence; do not silently expose proposal commands as available.

## Candidate documentation search library

`markdown_search(input, prefix)` validates the entire shared registry before performing literal command-name prefix matching. It preserves source, extension and proposal statuses and deterministic ordering, and explicitly reports no matches. This does not add a CLI option or qualify launcher availability. The existing pinned private dependency and unresolved Cargo lockfile remain blockers; Rust tests are not yet executed.
