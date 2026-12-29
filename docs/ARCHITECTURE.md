# Technical Architecture

**Version:** 0.3
**Target:** Windows desktop
**Pattern:** Modular monolith with layered boundaries

## 1. Proposed stack

| Layer | Technology | Reason |
|---|---|---|
| Desktop runtime | Tauri 2 | Native desktop packaging with web UI |
| Frontend | React + TypeScript | Component-based UI and typed contracts |
| Build tooling | Vite | Frontend development/build pipeline |
| Native backend | Rust | Tauri commands and domain/application services |
| Database | SQLite | Embedded local relational storage |
| Database access | rusqlite 0.44 | Synchronous embedded SQLite access with a bundled SQLite engine |
| Styling | Tailwind CSS | Consistent minimalist UI |
| Testing | Vitest + Rust tests | Frontend and backend/domain validation |

M1 decision: use rusqlite 0.44 with its bundled SQLite feature. This single-user local desktop application does not need an async database layer; rusqlite keeps repository operations direct and avoids depending on a system-installed SQLite library. Do not add SQLx or a second SQLite access path.

Do not let React UI execute arbitrary SQL. Use typed Tauri commands and Rust services.

## 2. Architecture style
Use a modular monolith: one desktop application, one local SQLite database, separate domain modules, no network backend or microservices in MVP.

### Layers
1. Presentation: React pages, components, forms, state, navigation.
2. Application: use cases, command orchestration, DTO mapping.
3. Domain: business rules, validation, calculations, domain types.
4. Infrastructure: SQLite repositories, migrations, filesystem backup, Tauri integration.

Dependencies point inward: presentation depends on application contracts; application depends on domain; infrastructure implements persistence details.

## 3. Module boundaries

### Dashboard
- Read-only queries/aggregations across domains.
- No ownership of domain writes.
- Dedicated query services; UI does not assemble complex SQL.

### Workout
- Owns sessions, exercise library, workout exercises, sets, fitness activity rules.

### Tasks
- Owns projects, tasks, status transitions, archive behavior, progress calculation.

### Finance
- Owns accounts, categories, transactions, entries, budgets, balance and budget calculations.
- Multi-row financial writes are atomic.
- Finance invariants tested at service and database integration levels.

### Settings/Data Management
- Owns preferences and manual backup/restore workflows.
- Coordinates database lifecycle and validation.

## 4. Application and persistence contracts

### Tauri commands
- Commands are transport adapters only: deserialize/validate transport shape, call one application use case, and map its result to a serializable response or safe error.
- Commands must not contain SQL, repository orchestration, or duplicate domain rules.
- Expose narrow commands for user actions rather than exposing repository methods directly.

### Application services
- Application services represent use cases, not collections of thin wrappers around domain methods.
- A use case coordinates record loading, related-record checks, domain transitions, persistence, and DTO mapping.
- Application services depend on repository contracts and domain types, not on SQLite row structures or Tauri state.
- Inputs and outputs use application DTOs. Domain entities remain internal to the business layer unless there is a deliberate, documented reason to expose a read model.
- Keep service methods cohesive and feature-oriented; avoid generic CRUD abstractions that hide business behavior.

### Domain
- Domain owns invariants, lifecycle transitions, and derived business calculations.
- Domain has no dependency on Tauri, rusqlite, SQLite, filesystem paths, or frontend DTOs.
- Domain methods reject invalid lifecycle transitions; they do not silently rewrite historical timestamps.

### Repositories
- Use feature-owned repositories for Projects and Tasks.
- Repositories own SQL, row mapping, and persistence concerns only.
- Repositories return typed domain records or persistence errors; they do not decide whether a project/task transition is allowed.
- Keep connection/transaction ownership explicit. A single operation that must update multiple records uses one SQLite transaction.
- Do not introduce a generic repository framework or event bus for this MVP.

### Error mapping
- Domain validation errors, application not-found/conflict errors, and infrastructure/database errors remain distinguishable inside Rust.
- Tauri commands map them to stable, safe messages or structured error responses.
- Do not expose raw SQLite errors, paths, or stack traces to the frontend.

## 5. Tasks repository contract decisions (M2.3)

- Repository ports live in `application/tasks/ports`; SQLite implementations live in `infrastructure/database/tasks`.
- `ProjectRepository` and `TaskRepository` expose feature-specific create, find-by-id, list, and save operations. No delete operation is exposed because project/task history is retained through archive lifecycle rules.
- Create inputs and query filters are application-owned DTOs. Repository methods return domain records; SQL row structures remain private to infrastructure.
- `ProjectFilter` and `TaskFilter` exclude archived records by default. For projects, this exclusion takes precedence over a requested `Archived` status: when `include_archived` is false, that combination returns no rows; when true, archived projects are eligible and the optional project-status filter applies normally. For tasks, archival is independent of `TaskStatus` (there is no `Archived` task status): `include_archived` controls whether archived tasks are eligible, while optional task-status, priority, and project filters continue to apply. Task project scope distinguishes all tasks, Inbox (`project_id IS NULL`), and one project.
- Application services validate and apply domain transitions before calling `save`. Repositories persist the supplied state and report missing rows; they do not choose lifecycle transitions.
- Task create must check project existence and non-archived status in the same SQLite write transaction as the insert. Task save performs that check only when `project_id` changes to a new project. An existing task remains editable when its current project is archived, and moving it to Inbox (`project_id = NULL`) is valid. Application/domain validation remains authoritative; repository checks close validation/persistence races.
- Repository errors distinguish missing records, invalid stored data, related-project failures, and storage failures. Application errors map repository not-found results into application-level not-found errors, map a related archived-project rejection to the domain `ArchivedProject` validation error, and preserve other persistence errors. Tauri commands perform the final safe transport mapping.
- M2.3 does not require a schema migration unless implementation/testing reveals a concrete schema limitation.

## 6. Data flow: create expense
1. React form validates basic input for immediate feedback.
2. React invokes typed Tauri command.
3. Command calls Finance application service.
4. Service validates rules and account/category state.
5. Repository begins SQLite transaction.
6. Repository inserts transaction and negative account entry.
7. Transaction commits.
8. Command returns typed result/error.
9. UI refreshes finance queries and affected dashboard data.

Frontend is not the authority for balances or transfer invariants.

## 7. Proposed repository structure

```text
PersonalOS/
├── src/
│   ├── app/
│   │   ├── layout/
│   │   ├── navigation/
│   │   └── routes/
│   ├── modules/
│   │   ├── dashboard/
│   │   ├── workout/
│   │   ├── tasks/
│   │   └── finance/
│   ├── shared/
│   │   ├── components/
│   │   ├── hooks/
│   │   ├── types/
│   │   └── utils/
│   └── main.tsx
├── src-tauri/
│   ├── src/
│   │   ├── commands/
│   │   ├── application/
│   │   ├── domain/
│   │   │   ├── workout/
│   │   │   ├── tasks/
│   │   │   └── finance/
│   │   ├── infrastructure/
│   │   │   ├── database/
│   │   │   └── backup/
│   │   └── lib.rs
│   ├── migrations/
│   └── tauri.conf.json
├── docs/
├── AI_CONTEXT.md
├── README.md
└── package.json
```

This is a target layout, not a requirement to create empty folders in advance. Follow idiomatic Rust/React conventions while preserving boundaries.

## 8. Persistence and migrations
- Database in OS application data directory, not repository or install directory.
- Enable SQLite foreign keys on every connection.
- Apply ordered, versioned migrations at startup.
- Use transactions for multi-row operations.
- Add indexes for frequent lookups.
- Never silently reset/recreate database when migration fails.
- Preserve original database and provide recoverable error.

## 9. Backup architecture
- Use SQLite online backup API or safe checkpoint/close-and-copy sequence.
- Include manifest metadata: format version, app version, schema version, creation timestamp.
- Validate restore candidate before replacing live data.
- Create safety backup before restore.
- Restore is exclusive; prevent concurrent writes.

## 10. Testing strategy
- Domain unit tests: task progress, workout validation, finance calculations, budget usage.
- Repository integration tests: migrations, foreign keys, CRUD, transaction rollback.
- Command tests: DTO validation and error mapping.
- Frontend tests: forms, empty states, navigation, rendering.
- E2E smoke tests: launch, create records, restart, verify persistence, backup, restore.
- Finance tests cover transfer atomicity and edits/deletions.

## 11. Constraints
- No microservices.
- No cloud dependency for core functionality.
- No direct SQL from React.
- No duplicated derived balances/progress in database.
- No speculative plugin system or premature generic repository/event bus.

## 12. M1 foundation decision

- SQLite access is owned exclusively by Rust infrastructure repositories through rusqlite.
- Each operation opens a connection from the application-managed database path; every connection enables foreign keys, a busy timeout, WAL journaling, and normal synchronous mode.
- The database lives in Tauri's application data directory, not in the repository or installation directory.
- Ordered SQL files are applied transactionally and tracked through SQLite `PRAGMA user_version`.
- A database with a schema version newer than the running application supports must be rejected without resetting or overwriting it.
