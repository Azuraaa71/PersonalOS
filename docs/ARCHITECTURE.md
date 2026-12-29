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
| Database access | SQLx or rusqlite | Repository-level access; choose one in foundation spike |
| Styling | Tailwind CSS | Consistent minimalist UI |
| Testing | Vitest + Rust tests | Frontend and backend/domain validation |

Choose exactly one SQLite library during the foundation spike. Prefer SQLx if async operations and query tooling fit; rusqlite is a simpler alternative. Do not use both.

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

## 4. Data flow: create expense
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

## 5. Proposed repository structure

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

## 6. Persistence and migrations
- Database in OS application data directory, not repository or install directory.
- Enable SQLite foreign keys on every connection.
- Apply ordered, versioned migrations at startup.
- Use transactions for multi-row operations.
- Add indexes for frequent lookups.
- Never silently reset/recreate database when migration fails.
- Preserve original database and provide recoverable error.

## 7. Backup architecture
- Use SQLite online backup API or safe checkpoint/close-and-copy sequence.
- Include manifest metadata: format version, app version, schema version, creation timestamp.
- Validate restore candidate before replacing live data.
- Create safety backup before restore.
- Restore is exclusive; prevent concurrent writes.

## 8. Testing strategy
- Domain unit tests: task progress, workout validation, finance calculations, budget usage.
- Repository integration tests: migrations, foreign keys, CRUD, transaction rollback.
- Command tests: DTO validation and error mapping.
- Frontend tests: forms, empty states, navigation, rendering.
- E2E smoke tests: launch, create records, restart, verify persistence, backup, restore.
- Finance tests cover transfer atomicity and edits/deletions.

## 9. Constraints
- No microservices.
- No cloud dependency for core functionality.
- No direct SQL from React.
- No duplicated derived balances/progress in database.
- No speculative plugin system or premature generic repository/event bus.
