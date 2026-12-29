# Implementation Roadmap

**Version:** 0.3

Work in small, verifiable vertical slices. Do not implement all UI screens before persistence and business rules are understood.

## M0 — Requirements baseline
**Status:** Complete.

Deliverables: PRD, functional/non-functional requirements, system rules, logical data model, architecture proposal, acceptance criteria.
Exit: product scope and default business rules accepted.

## M1 — Foundation spike and architecture finalization
**Status:** Complete — Windows development launch, TypeScript typecheck, frontend production build, Rust unit tests, SQLite initialization, and database restart validation passed locally.

Deliverables:
- Confirm Tauri 2 + React + TypeScript toolchain on Windows.
- Choose one Rust SQLite library (rusqlite).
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
**Status:** In progress — M2.1 and M2.2 implementation and local Rust validation are complete. M2.3 persistence and Tauri command integration has not started.

Deliverables: Projects CRUD/archive, Tasks CRUD/status/priority/due date, Inbox, progress and filters.
Validation: unit tests for progress/overdue rules; integration tests for archive and foreign keys; persistence across restart.

### M2.1 — Database foundation
**Status:** Implemented and locally validated.

- Added versioned migration `0002_tasks.sql` for `projects` and `tasks`.
- Preserved migration `0001_initial.sql`; existing v1 databases upgrade to schema v2 without resetting metadata.
- Added status, priority, non-empty title, date-shape, completion timestamp, and project date-range constraints.
- Added indexes for project/status/due-date, task status/due-date, priority, and archive filtering.
- Added migration, upgrade-preservation, archive-retention, foreign-key, Inbox, and constraint integration tests.
- Local validation completed as part of the successful Rust test run on the M2 foundation branch.

### M2.2 — Domain & application rules
**Status:** Implemented and locally validated.

- Added typed Project and Task models and validated ISO date values.
- Enforced project/task lifecycle transitions, task assignment, overdue rules, and derived project progress.
- Kept application services independent of SQLite and UI.
- Added focused unit tests for domain invariants.
- Local validation: `cargo test` — 20 passed, 0 failed. Rust formatting was applied and `cargo fmt --check` completed without formatting differences.
- Remaining compiler warnings are primarily unused/dead-code warnings because the domain/application layer is not yet connected to persistence and Tauri commands. Reassess them during M2.3 integration.

### M2.3 — Persistence & Tauri commands
**Status:** Not started.

- Implement SQLite repositories for Projects and Tasks.
- Connect application services to repositories.
- Add typed Tauri commands for project and task workflows.
- Preserve domain validation and lifecycle rules at the application boundary.
- Add repository and command-level integration tests, including persistence across restart.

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
