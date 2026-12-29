# AI Coding Assistant Context — PersonalOS

You are contributing to PersonalOS, a local-first Windows desktop application for one user.

## Read first
1. README.md
2. docs/PRD.md
3. docs/REQUIREMENTS.md
4. docs/SYSTEM_RULES.md
5. docs/DATA_MODEL.md
6. docs/ARCHITECTURE.md
7. docs/ACCEPTANCE_CRITERIA.md
8. docs/ROADMAP.md

## Non-negotiable constraints
- Target Windows desktop; minimalist UI.
- Single user; no authentication or role system in MVP.
- Local SQLite; core features work offline.
- Workout combines strength training and general fitness in a unified view.
- Tasks are project-based; unassigned tasks appear in an Inbox.
- Finance includes accounts, income, expense, transfers, categories, and flexible-period budgets.
- Project removal means archive, never destructive cascade deletion.
- Backup/restore is manual in MVP.
- IDR is the only supported currency in MVP.

## Architecture rules
- Modular monolith with clear domain boundaries.
- UI components must not contain business rules or SQL.
- React calls typed application commands; commands invoke application/domain services; repositories own persistence.
- Domain rules must be testable without rendering UI.
- Use rusqlite as the only SQLite access library; do not add SQLx or direct frontend SQL.
- All schema changes use versioned SQLite migrations.
- Enable foreign keys and appropriate indexes.
- Financial operations must be atomic.
- Never silently discard or overwrite user data.
- Avoid speculative abstractions and unnecessary frameworks.
- No cloud services, telemetry, or external integrations without explicit approval.

## Financial integrity
- Store money as integer rupiah, never floating point.
- Transaction amount is positive; direction is represented by type and signed entries.
- Transfers create exactly two equal-and-opposite entries atomically.
- Transfers are not income or expenses.
- Balance derives from opening balance plus signed entries.
- Budget spending counts expense transactions only, not transfers.
- Inactive accounts cannot be used for new transactions.

## Workflow
1. Inspect repository and working tree before editing.
2. Implement one milestone or vertical slice at a time.
3. State assumptions when requirements are genuinely unclear.
4. Add unit tests for domain rules and integration tests for persistence.
5. Run formatting, lint, type-check, tests, and production build where configured.
6. Report changed files, actual validation results, limitations, and next step.
7. Never claim tests passed unless they ran.
8. Do not expand scope beyond the current milestone without approval.

## Definition of done
- Requirements and edge cases are implemented.
- Validation and error states are handled.
- Data persists across application restart.
- Tests cover core success and failure paths.
- UI remains usable at supported desktop sizes.
- No unrelated refactoring is bundled into the change.
