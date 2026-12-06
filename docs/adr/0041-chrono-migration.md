# 0041 — Replace unmaintained chrono before its audit waiver expires

- **Status:** Proposed
- **Date:** 2026-12-06
- **Deciders:** repository owner
- **Tags:** supply-chain, dependencies

## Context and Problem Statement

RustSec advisory RUSTSEC-2026-0543 marks `chrono` (0.4.44 in `Cargo.lock`)
as unmaintained. It reports no vulnerability, and there is no patched
release to move to. `cargo audit` and `cargo deny` both fail on it, so
PR #35 adds a time-bounded waiver in `deny.toml` and `.cargo/audit.toml`
that expires on **2027-03-06** ([ADR-0014](0014-supply-chain-pinning.md)
requires every waiver to cite an expiry and a follow-up).

`chrono` is a direct dependency of two separate Cargo workspaces:

- the root workspace's top-level crate (`Cargo.toml`): 16 references in
  7 files under `src/`, mostly `src/lean_agentic/`
- the AIMDS workspace (`AIMDS/Cargo.toml`, with its own lockfile) and its
  crates `aimds-core`, `aimds-analysis`, `aimds-detection` and
  `aimds-response`: 69 references in 16 files

That is 85 references in total.

## Decision Drivers

- The waiver must not be renewed silently: an unmaintained time library
  will not receive fixes if a real vulnerability appears.
- Timestamps cross crate boundaries and are serialised (serde), so the
  replacement must keep wire formats stable or migrate them deliberately.
- The migration must fit inside the waiver window.

## Considered Options

1. **Migrate to `jiff`.** Modern API with time-zone support built in and
   serde support. Closest to `chrono`'s `DateTime<Tz>` model.
2. **Migrate to `time` 0.3.** Mature and widely used. Smaller API; needs
   `time-tz` or similar for named zones.
3. **Renew the waiver.** Keep `chrono` and re-review each quarter.

## Decision Outcome

**Proposed option: migrate to `jiff` or `time`, chosen after a spike on
`src/lean_agentic/`** (5 of the root crate's 7 files that use `chrono`), so
the waiver can be deleted before 2027-03-06. Renewing the waiver is the
fallback only if the spike shows a blocking gap. A renewal is a changed
decision, so it needs a new ADR that supersedes this one.

### Positive consequences

- Removes the only RustSec waiver that has no upstream end date.
- Forces an inventory of serialised timestamp formats.

### Negative consequences

- Touches 85 references across two workspaces (root and AIMDS).
- Serialised timestamps may change format and need compatibility tests.

## Acceptance

- `RUSTSEC-2026-0543` is removed from `deny.toml` and `.cargo/audit.toml`.
- `cargo tree -i chrono` returns no match in the root workspace.
- `cargo tree -i chrono --manifest-path AIMDS/Cargo.toml` returns no match
  in the AIMDS workspace.
- `cargo deny check advisories` and `cargo audit` pass without the waiver.
