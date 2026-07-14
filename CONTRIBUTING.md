# Contributing to Vela Protocol

Welcome, and thank you for your interest in Vela Protocol. This guide explains how to contribute effectively within the **Stellar Drips Wave** funding program, earn on-chain points, and help build a production-grade DeFi protocol on Soroban.

---

## Table of Contents

1. [Drips Wave Overview](#drips-wave-overview)
2. [Sprint Strategy](#sprint-strategy)
3. [Finding an Issue](#finding-an-issue)
4. [Development Setup](#development-setup)
5. [PR Standards](#pr-standards)
6. [Review Process](#review-process)
7. [Point Tiers](#point-tiers)
8. [Code of Conduct](#code-of-conduct)

---

## Drips Wave Overview

Vela Protocol is a registered repository in the [Stellar Drips Wave](https://drips.network) program. Every merged PR that closes a `drips-wave`-tagged issue earns the contributor on-chain points. Points are allocated per issue according to complexity (see [Point Tiers](#point-tiers)) and distributed at the end of each Wave cycle.

**Key rules:**
- One contributor per issue at a time. Comment `I'm working on this` to claim it.
- Work must be completed within **one Wave cycle (≈ 1 week)** unless the issue is explicitly marked `multi-week`.
- All PRs must include `Closes #ISSUE_NUMBER` in the description to trigger automatic point attribution.

---

## Sprint Strategy

The protocol is decomposed into **vertical slices** — each issue delivers a complete, tested, reviewable unit of functionality. No issue requires knowledge of the full codebase.

### Wave Cycle Structure

| Day | Activity |
|---|---|
| Mon | New issues published; contributors claim tasks |
| Mon–Fri | Implementation + self-review |
| Fri | PR submitted; review begins |
| Mon (next) | Merge or revision requested; points allocated |

### Issue Sizing

Issues are sized to fit within one cycle:

- **Trivial (100 pts)**: < 4 hours. Single function, documentation, or test coverage gap.
- **Medium (150 pts)**: 1–2 days. A complete contract function with unit tests.
- **High (200 pts)**: 3–5 days. A full contract module or cross-contract integration.

Large features are pre-split by maintainers into sequenced issues with explicit dependency notes.

---

## Finding an Issue

1. Browse [Issues](../../issues) filtered by `drips-wave`.
2. Read the full issue including **Acceptance Criteria** before claiming.
3. Comment `I'm working on this` — maintainers will assign you within 24 hours.
4. If you are inactive for 3 days without an update, the issue may be re-opened.

---

## Development Setup

```bash
# 1. Install Rust (stable)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup target add wasm32-unknown-unknown

# 2. Install soroban-cli
cargo install --locked soroban-cli

# 3. Clone and build
git clone https://github.com/Macnelson9/Stellar-Protocol
cd Stellar-Protocol
cargo build --workspace
cargo test --workspace
```

---

## PR Standards

- **Branch naming**: `feat/<issue-number>-short-description` or `fix/<issue-number>-short-description`.
- **Commit messages**: imperative mood, ≤ 72 chars (`Add jump-rate borrow_rate function`).
- **PR description** must include:
  - `Closes #ISSUE_NUMBER`
  - Summary of changes (2–5 sentences)
  - How to test / reproduce
- **No `#[allow(unused)]`** without a comment explaining why.
- All `cargo clippy` warnings must be resolved before review.
- Every new public function must have a doc comment (`///`).

---

## Review Process

1. Maintainer assigns a reviewer within 24 hours of PR submission.
2. Reviewer checks: correctness, test coverage, Soroban best practices, clippy clean.
3. At most **two revision rounds** before a decision (merge or close).
4. Maintainer merges with a squash commit; points are attributed to the PR author.

**Acceptance bar:**
- All existing tests pass (`cargo test --workspace`).
- New code has ≥ 80 % line coverage for the changed module (verified via `cargo-tarpaulin` or equivalent).
- No `unsafe` blocks without explicit maintainer approval.

---

## Point Tiers

| Tier | Points | Typical Scope |
|---|---|---|
| Trivial | 100 | Doc fix, single test, minor helper function |
| Medium | 150 | Complete contract function + unit tests |
| High | 200 | Full module, cross-contract integration, security-critical path |

Points are non-transferable and attributed on-chain to the GitHub account linked to your Drips wallet.

---

## Code of Conduct

All contributors are expected to follow the [Contributor Covenant v2.1](https://www.contributor-covenant.org/version/2/1/code_of_conduct/). Harassment, gatekeeping, or bad-faith reviews will result in removal from the program.
