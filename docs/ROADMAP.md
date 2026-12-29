# Implementation Roadmap

**Version:** 0.3

Work in small, verifiable vertical slices. Do not implement all UI screens before persistence and business rules are understood.

## M0 — Requirements baseline
**Status:** Added to this repository.

Deliverables: PRD, functional/non-functional requirements, system rules, logical data model, architecture proposal, acceptance criteria.
Exit: product scope and default business rules accepted.

## M1 — Foundation spike and architecture finalization
**Status:** Complete — desktop shell, rusqlite integration, versioned migrations, typed command example, and local Windows validation completed.

Deliverables:
- Confirm Tauri 2 + React + TypeScript toolchain on Windows.
- Choose one Rust SQLite library (SQLx or rusqlite).
- Initialize repository and app shell.
- Confirm application data directory.
- Implement database connection and first migration.
- Enable foreign keys and migration failure handling.
- Add typed command example and error mapping.
- Add basic CI/check scripts if appropriate.

Validation:
- App launches in development.
- SQLite database is created in correct user data directory.
- Migration runs and survives restart.
- Sample command reads/writes through backend repository, not direct frontend SQL.

## M2 — Tasks vertical slice
**Status:** In progress — M2.1 database foundation implemented on `feature/m2.1-tasks-database`; local validation pending.

Deliverables: Projects CRUD/archive, Tasks CRUD/status/priority/due date, Inbox, progress and filters.
Validation: unit tests for progress/overdue rules; integration tests for archive and foreign keys; persistence across restart.

### M2.1 — Database foundation
- Added versioned migration `0002_tasks.sql` for `projects` and `tasks`.
- Preserved migration `0001_initial.sql`; existing v1 databases upgrade to schema v2 without resetting metadata.
- Added status, priority, non-empty title, date-shape, completion timestamp, and project date-range constraints.
- Added indexes for project/status/due-date, task status/due-date, priority, and archive filtering.
- Added migration, upgrade-preservation, archive-retention, foreign-key, and constraint integration tests.
- **Pending:** run `cargo test` and the Windows desktop smoke test locally before considering M2.1 complete.

## M3 — Workout vertical slice
Deliverables: Exercise library, unified history, strength session/exercise/set flows, general fitness activity flow.
Validation: domain validation tests; parent/child persistence/deletion tests; dashboard workout query.

## M4 — Finance vertical slice
Deliverables: Accounts, categories, income, expense, transfer, balance queries, flexible budgets.
Validation: atomicity/rollback, edit/delete/void consistency, budget calculations, integer-only money.

## M5 — Dashboard and analytics
Deliverables: Daily overview, Monday–Sunday weekly summary, aggregation queries, quick actions and source navigation.
Validation: cross-check metrics, exclude transfers from income/expense totals, avoid ambiguous overlapping budget summaries.

## M6 — Data management and stabilization
Deliverables: Manual backup, validated restore, safety backup before restore, error handling, UX polish, Windows packaging.
Validation: full acceptance checklist, restart/persistence, corrupt backup and failed restore, clean install smoke test.

## Suggested order
Tasks first to validate CRUD/persistence; Workout second for parent/child records; Finance third for stricter integrity; Dashboard after source modules exist; backup/release hardening before MVP sign-off.
