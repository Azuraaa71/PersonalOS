# Data Model & Database Design

**Version:** 0.3  
**Database:** SQLite

This is the proposed logical schema. Exact SQL types, indexes, and migrations are implementation artifacts to finalize in M1.

## 1. Conventions
- SQLite INTEGER PRIMARY KEY for internal IDs.
- TEXT for ISO date/date-time strings and enums.
- Money: integer IDR rupiah.
- Distance: integer meters.
- Weight: integer grams.
- Duration: integer minutes.
- Boolean: integer 0 or 1.
- Enable PRAGMA foreign_keys = ON.
- Add created_at and updated_at where records are user-managed.
- Prefer archive/deactivate fields over destructive deletion for reference data.

## 2. Workout entities

### workout_sessions
- id PK
- session_date TEXT NOT NULL
- activity_type TEXT NOT NULL (strength, running, cycling, walking, swimming, mobility, other)
- title TEXT NULL
- duration_minutes INTEGER NULL
- distance_meters INTEGER NULL
- calories_kcal INTEGER NULL
- notes TEXT NULL
- created_at, updated_at

### exercises
- id PK
- name TEXT NOT NULL
- category TEXT NULL
- equipment TEXT NULL
- description TEXT NULL
- is_archived INTEGER NOT NULL DEFAULT 0
- created_at, updated_at
- Avoid case-insensitive duplicate active names where practical.

### workout_exercises
- id PK
- session_id FK -> workout_sessions.id
- exercise_id FK -> exercises.id
- sort_order INTEGER NOT NULL
- notes TEXT NULL

### workout_sets
- id PK
- workout_exercise_id FK -> workout_exercises.id
- set_number INTEGER NOT NULL
- reps INTEGER NULL
- weight_grams INTEGER NULL
- is_completed INTEGER NOT NULL DEFAULT 1
- Unique (workout_exercise_id, set_number)

General fitness uses workout_sessions directly without strength child rows. Strength sessions use child exercises and sets.

## 3. Tasks entities

### projects
- id PK
- name TEXT NOT NULL
- description TEXT NULL
- status TEXT NOT NULL (active, completed, archived)
- start_date TEXT NULL
- due_date TEXT NULL
- archived_at TEXT NULL
- created_at, updated_at

### tasks
- id PK
- project_id FK -> projects.id NULL
- title TEXT NOT NULL
- description TEXT NULL
- status TEXT NOT NULL (todo, in_progress, completed)
- priority TEXT NOT NULL (low, medium, high)
- due_date TEXT NULL
- completed_at TEXT NULL
- archived_at TEXT NULL
- created_at, updated_at

Use ON DELETE RESTRICT for project/task references. Project archive is standard removal path. Unassigned tasks (project_id IS NULL) appear in Inbox.

## 4. Finance entities

### accounts
- id PK
- name TEXT NOT NULL
- account_type TEXT NOT NULL (cash, bank, e_wallet, other)
- opening_balance_idr INTEGER NOT NULL DEFAULT 0
- is_active INTEGER NOT NULL DEFAULT 1
- created_at, updated_at

### categories
- id PK
- name TEXT NOT NULL
- category_type TEXT NOT NULL (income, expense)
- is_active INTEGER NOT NULL DEFAULT 1
- created_at, updated_at
- Consider unique active name per category type.

### transactions
- id PK
- transaction_type TEXT NOT NULL (income, expense, transfer)
- amount_idr INTEGER NOT NULL CHECK (amount_idr > 0)
- transaction_date TEXT NOT NULL
- category_id FK -> categories.id NULL (required for income/expense; NULL for transfer)
- description TEXT NULL
- created_at, updated_at
- Optional voided_at TEXT.

### transaction_entries
- id PK
- transaction_id FK -> transactions.id
- account_id FK -> accounts.id
- amount_signed_idr INTEGER NOT NULL CHECK (amount_signed_idr != 0)
- created_at
- Income has one positive entry.
- Expense has one negative entry.
- Transfer has exactly two equal-and-opposite entries.

Cross-row invariants must be enforced by Finance service within one SQL transaction and covered by tests.

### budgets
- id PK
- name TEXT NOT NULL
- period_type TEXT NOT NULL (weekly, monthly, custom)
- period_start TEXT NOT NULL
- period_end TEXT NOT NULL
- created_at, updated_at

### budget_categories
- id PK
- budget_id FK -> budgets.id
- category_id FK -> categories.id
- limit_idr INTEGER NOT NULL CHECK (limit_idr > 0)
- Unique (budget_id, category_id)

## 5. Relationships
- workout_sessions 1—many workout_exercises.
- exercises 1—many workout_exercises.
- workout_exercises 1—many workout_sets.
- projects 1—many tasks; task project reference is optional.
- transactions 1—many transaction_entries.
- accounts 1—many transaction_entries.
- categories 1—many transactions.
- budgets 1—many budget_categories.
- categories 1—many budget_categories.

## 6. ER diagram

```mermaid
erDiagram
  WORKOUT_SESSIONS ||--o{ WORKOUT_EXERCISES : includes
  EXERCISES ||--o{ WORKOUT_EXERCISES : references
  WORKOUT_EXERCISES ||--o{ WORKOUT_SETS : contains
  PROJECTS ||--o{ TASKS : groups
  TRANSACTIONS ||--|{ TRANSACTION_ENTRIES : posts
  ACCOUNTS ||--o{ TRANSACTION_ENTRIES : receives
  CATEGORIES ||--o{ TRANSACTIONS : categorizes
  BUDGETS ||--|{ BUDGET_CATEGORIES : allocates
  CATEGORIES ||--o{ BUDGET_CATEGORIES : budgeted_in
```

## 7. Important indexes
- tasks(project_id, status, due_date)
- tasks(status, due_date)
- workout_sessions(session_date, activity_type)
- workout_exercises(session_id)
- workout_sets(workout_exercise_id, set_number)
- transaction_entries(account_id, transaction_id)
- transactions(transaction_date, transaction_type)
- transactions(category_id, transaction_date)
- budget_categories(budget_id, category_id)

## 8. Derived data
Do not store duplicate source-of-truth values for account balance, project progress, budget spent amount, or dashboard weekly totals. Compute them from authoritative records. Cache only after profiling proves it necessary.
