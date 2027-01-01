# PersonalOS

**A local-first Windows desktop workspace for personal productivity, fitness, and financial health.**

> Product specification baseline: v0.3 (2026-12-29)

## Product direction

PersonalOS combines Workout (general fitness and strength training), project-based Tasks, and Finance (accounts, transactions, transfers, categories, and flexible-period budgets). Dashboard provides daily and weekly summaries.

## Product decisions

| Area | Decision |
|---|---|
| Platform | Windows desktop |
| UI | Minimalist |
| User model | Single user, local device |
| Data strategy | Local-first, offline-capable |
| Workout | Unified view for strength and general fitness |
| Tasks | Project-based; unassigned inbox tasks are allowed |
| Finance | Accounts, categories, transactions, transfers, budgets |
| Budget periods | Weekly, monthly, or custom date range |
| Project removal | Archive; preserve tasks and history |
| Backup | Manual backup and restore |
| Default currency | IDR; one base currency in MVP |
| Cloud sync | Out of MVP |

## Technology baseline

- Tauri 2 desktop runtime
- React + TypeScript + Vite frontend
- Rust application/backend layer
- SQLite through **rusqlite** (bundled SQLite)
- Tailwind CSS
- Frontend type-check/build and Rust unit tests

### Architecture decisions

- Modular monolith with presentation, application, domain, and infrastructure boundaries.
- React invokes typed Tauri commands; it never executes SQL directly.
- Rust application services coordinate domain behavior and repositories.
- SQLite schema changes are versioned migrations.
- SQLite foreign keys are enabled for every connection.
- Financial values will use integer rupiah, never floating point.
- Core features remain local and offline; no cloud, telemetry, or external integrations in MVP.

## Repository documents

- [AI_CONTEXT.md](AI_CONTEXT.md) — instructions for AI coding assistants.
- [docs/PRD.md](docs/PRD.md) — product vision, goals, and scope.
- [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) — functional and non-functional requirements.
- [docs/SYSTEM_RULES.md](docs/SYSTEM_RULES.md) — business rules and system flows.
- [docs/DATA_MODEL.md](docs/DATA_MODEL.md) — entities, relationships, constraints, and ERD.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — technology and module boundaries.
- [docs/ACCEPTANCE_CRITERIA.md](docs/ACCEPTANCE_CRITERIA.md) — MVP completion criteria.
- [docs/ROADMAP.md](docs/ROADMAP.md) — implementation milestones.

## Development prerequisites (Windows)

- Node.js 20.19+ or a compatible newer LTS release.
- Rust stable toolchain.
- Microsoft C++ Build Tools with the **Desktop development with C++** workload.
- Microsoft Edge WebView2 Runtime (normally present on supported Windows 10/11 installations).

### Install and run

```powershell
npm install
npm run tauri dev
```

### Validate

```powershell
npm run typecheck
npm run build
cargo test --manifest-path src-tauri/Cargo.toml
```

The first Rust build downloads and compiles dependencies, including the bundled SQLite library. It may take longer than subsequent builds.

## Current implementation status

- [x] M0 — Requirements baseline.
- [x] M1 — Foundation spike (Windows development launch, TypeScript typecheck, frontend production build, Rust tests, SQLite initialization, and restart validation passed locally).
- [ ] M2 — Tasks vertical slice (M2.1 database foundation and M2.2 domain/application rules implemented and locally validated; M2.3.1 repository contracts implemented and reviewed, awaiting final Windows validation; SQLite persistence and Tauri command integration remain).
- [ ] M3 — Workout vertical slice.
- [ ] M4 — Finance vertical slice.
- [ ] M5 — Dashboard and analytics.
- [ ] M6 — Data management and stabilization.

The module pages currently act as navigation placeholders. No task, workout, or finance records are fabricated or persisted yet.
