# Contributing to Yersu

Yersu is a project that grows in the spirit of imece (the Anatolian tradition of neighbours working together on one
task). You can contribute without writing code; in fact the most valuable contributions are knowledge packs.

## Types of contribution

| What | Where | Code required |
|---|---|---|
| Knowledge pack (plant/animal knowledge, sourced) | `packs/` | No |
| Eval question | `eval/questions.toml` | No |
| Bug report, suggestion | GitHub issues | No |
| Design proposal | `docs/rfc/` | No |
| Rust code | `crates/` | Yes |
| Python (data/ML) | `ml/` | Yes |

## 1. Contributing a knowledge pack

Guide: [packs/README.md](packs/README.md). Summary:

1. Create `pack.yaml` and `sources.yaml` under `packs/<crop|livestock>/<id>/`, or add to an existing pack.
2. Write the sources first, then the facts. Each fact is a single claim, in your own words, with at least one source.
3. Choose the source's license tier honestly (`open`, `free_copyrighted`, `paywalled`); the rules are in
   [RFC-0004](docs/rfc/0004-data-and-sources.md). Do not copy copyrighted text.
4. Open and check the links yourself. Do not add a source suggested by AI without verifying it.
5. Mark health and medicine topics with `sensitive: true`; do not write exact doses.
6. Validate against the schema (command in packs/README.md) and open a pull request. The pack starts in `draft` status.

**What pack review checks:** whether every fact has a source, whether the source really says it, whether the license
tier is correct, whether text was copied, whether there is personal data.

## 2. Contributing code

1. If it is a large change, open an issue first. A new crate, a heavy dependency or a schema change requires an RFC.
2. Rules: [AGENTS.md](AGENTS.md) (code style, dependency direction, prohibitions).
3. Before submitting:
   ```sh
   cargo fmt --all --check
   cargo clippy --workspace --all-targets -- -D warnings
   cargo test --workspace
   (cd ml && uv sync --locked)      # if ml/ changed
   ```
4. Commit messages in [Conventional Commits](https://www.conventionalcommits.org/) format:
   `feat(tools): ...`, `fix(core): ...`, `docs(rfc): ...`, `chore: ...`, `ci: ...`.
5. If a schema changed, update the Rust type in the same commit.

## 3. RFC process

Important decisions are made via RFCs: [RFC-0000](docs/rfc/0000-rfc-process.md). In short: write the
`docs/rfc/NNNN-short-name.md` file from the template in `Draft` status, open a pull request, discussion happens in the
PR, the project owner makes the decision.

## Contributing with AI tools

You may use AI. Conditions ([RFC-0005](docs/rfc/0005-ai-assisted-development.md)): you must have read and understood
the output, tests must pass, every source and link in packs must have been verified by you.

## License

Contributions are published under the [Apache-2.0](LICENSE) license. By opening a pull request you agree to this.
