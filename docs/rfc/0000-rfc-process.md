# RFC 0000: RFC process

- Status: Draft
- Author: Kayra
- Date: 2026-12-14

## Summary

In Yersu, important decisions are made with RFC (Request for Comments) documents. An RFC puts in writing why a
change is needed, how it will be made and why the alternatives were not chosen. This document explains when an RFC
is required, how it is written and how it is numbered.

## Motivation

- The project starts with one person but will open up to a community. The reasoning behind decisions should live in
  the repo, not in people's heads.
- AI agents (Claude Code, Qwen Code) work in this repo. Agents read the architecture from RFCs, not from
  conversations. Written decisions are a precondition for agents to work consistently.
- Writing a decision down forces you to think it through. The "Alternatives" section catches rushed decisions.

## Design

### When an RFC is required

An RFC is required for:
- A new crate, a new external service or a heavy dependency (e.g. a vector database, a model runner).
- A backward-incompatible change to a schema under `schemas/`.
- Model selection, fine-tuning decisions, anything that affects the memory budget.
- A change that affects the product principles (local, sourced, open).
- Moving into a new domain on the roadmap (e.g. small livestock).

An RFC is not required for:
- Bug fixes, tests, documentation fixes.
- A new knowledge pack (`packs/`) that fits the existing schema. Packs go through their own review process, see
  `CONTRIBUTING.md`.
- Implementing work an RFC has already decided.

If you are unsure, open a GitHub issue first and ask.

### Numbering and file names

- File: `docs/rfc/NNNN-short-name.md`. `NNNN` is four digits, the next free number. The short name is English, ASCII,
  hyphenated.
- `0000` is this document. Once assigned, a number never changes; rejected RFCs are not deleted either.

### Template

```markdown
# RFC NNNN: Title

- Status: Draft
- Author: Name
- Date: YYYY-MM-DD

## Summary
One paragraph: what is proposed.

## Motivation
Which problem is solved, why now.

## Design
How it will work. Data flow, types, schemas, memory impact.

## Alternatives
Other paths considered and why they were not chosen.

## Open questions
Questions without an answer yet.
```

The language is English. Code, type and field names stay in English. The em dash character is not used.

### Statuses

| Status | Meaning |
|---|---|
| Draft | Being written, open for discussion. |
| Accepted | Decided, ready to implement. |
| Implemented | Has a counterpart in code. |
| Rejected | Not accepted; the rationale is added to the document. |
| Superseded by NNNN | A newer RFC changed this decision. |

### Process

1. Open the RFC as a pull request in `Draft` status.
2. Discussion happens on the PR. Changes are added to the same PR.
3. The decision maker (for now the project owner, Kayra) sets the status to `Accepted` or `Rejected` and the PR is
   merged.
4. Implementation happens in separate PRs that reference the RFC. When finished, the status becomes `Implemented`.
5. If a substantial change to an accepted RFC is needed, a new RFC is written; the old RFC's status becomes
   `Superseded by NNNN`. Small fixes such as typos can be made directly.

AI agents may write RFC drafts but cannot change the status; the decision always belongs to a human.
Step-by-step guide for agents: `.claude/skills/write-rfc/SKILL.md`.

## Alternatives

- **GitHub issues/discussions only:** Easy, but decisions get scattered, agents cannot read them and they fade over
  time.
- **ADR (Architecture Decision Record):** A shorter format. In Yersu, decisions are not only architectural (product
  principles, data licenses), and the "Motivation" and "Open questions" sections are valuable in the learning
  process. That is why RFC was chosen.
- **No documents at all:** Fast for a one-person start, but expensive when opening up to a community and working
  with agents.

## Open questions

- Who will be the decision maker when the community grows (e.g. a small core team)?
- How long should an RFC stay open for comments?
