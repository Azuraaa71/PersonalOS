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

## Documents
- [AI_CONTEXT.md](AI_CONTEXT.md) — instructions for AI coding assistants.
- [docs/PRD.md](docs/PRD.md) — product vision, goals, and scope.
- [docs/REQUIREMENTS.md](docs/REQUIREMENTS.md) — functional and non-functional requirements.
- [docs/SYSTEM_RULES.md](docs/SYSTEM_RULES.md) — business rules and system flows.
- [docs/DATA_MODEL.md](docs/DATA_MODEL.md) — entities, relationships, constraints, and ERD.
- [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) — technology and module boundaries.
- [docs/ACCEPTANCE_CRITERIA.md](docs/ACCEPTANCE_CRITERIA.md) — MVP completion criteria.
- [docs/ROADMAP.md](docs/ROADMAP.md) — implementation milestones.

## MVP principles
- Core features work offline.
- One SQLite database; domain modules own their business rules.
- UI must not issue SQL directly.
- Financial writes must be atomic and validated.
- Database changes use versioned migrations.
- Preserve user data by default; archive rather than destructive cascade-delete.
- Build incrementally and test each domain before dashboard integration.

## Current status
Requirements baseline only. The application itself has not been implemented yet.
