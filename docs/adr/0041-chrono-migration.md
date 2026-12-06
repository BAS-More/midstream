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

`chrono` is a direct dependency of:

- the workspace root (`Cargo.toml`)
- `crates/nanosecond-scheduler`
- the AIMDS crates (`aimds-core`, `aimds-analysis`, `aimds-detection`,
  `aimds-response`)

A search for `chrono::` finds 85 call sites.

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

**Proposed option: migrate to `jiff` or `time`, chosen per crate after a
spike on `nanosecond-scheduler`** (the hottest timing path), so the waiver
can be deleted before 2027-03-06. Renewing the waiver is the fallback only
if the spike shows a blocking gap, and a renewal needs a fresh entry in
this ADR.

### Positive consequences

- Removes the only RustSec waiver that has no upstream end date.
- Forces an inventory of serialised timestamp formats.

### Negative consequences

- Touches ~85 call sites across workspace and AIMDS crates.
- Serialised timestamps may change format and need compatibility tests.

## Acceptance

- `RUSTSEC-2026-0543` is removed from `deny.toml` and `.cargo/audit.toml`.
- `cargo tree -i chrono` returns no match for the workspace.
- `cargo deny check advisories` and `cargo audit` pass without the waiver.
