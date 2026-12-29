# Functional & Non-Functional Requirements

**Version:** 0.3

Priority definitions: MUST = required for MVP; SHOULD = valuable follow-up; COULD = deferred unless time permits after MUST/SHOULD work.

## 1. Application shell

| ID | Requirement | Priority |
|---|---|---|
| APP-01 | Launch as a native Windows desktop application | MUST |
| APP-02 | Persistent navigation to Dashboard, Workout, Tasks, Finance, Settings | MUST |
| APP-03 | Loading, empty, success, and error states | MUST |
| APP-04 | Preserve committed data across restart | MUST |
| APP-05 | Usable minimum desktop window size | MUST |
| APP-06 | Keyboard-accessible primary actions | SHOULD |

## 2. Dashboard

| ID | Requirement | Priority |
|---|---|---|
| DB-01 | Show current local date and daily overview | MUST |
| DB-02 | Show today's tasks and overdue count | MUST |
| DB-03 | Show workout activity today/recent period | MUST |
| DB-04 | Show total account balance and period finance summary | MUST |
| DB-05 | Show weekly task and workout summary | MUST |
| DB-06 | Show selected budget usage | MUST |
| DB-07 | Quick actions for task, workout, transaction | SHOULD |
| DB-08 | Navigate from summary metrics to source module | SHOULD |

## 3. Workout

| ID | Requirement | Priority |
|---|---|---|
| WK-01 | Create, view, edit, delete workout session/activity | MUST |
| WK-02 | Unified history for all workout types | MUST |
| WK-03 | Strength-training sessions | MUST |
| WK-04 | Exercise library | MUST |
| WK-05 | Multiple exercises per strength session | MUST |
| WK-06 | Multiple sets per exercise | MUST |
| WK-07 | Reps and optional load per set | MUST |
| WK-08 | General fitness activity types | MUST |
| WK-09 | Duration and optional distance/calories | MUST |
| WK-10 | Filter history by date and activity type | SHOULD |
| WK-11 | Basic workout statistics | SHOULD |
| WK-12 | Reusable workout templates | COULD |
| WK-13 | Body measurements | COULD |

## 4. Tasks & projects

| ID | Requirement | Priority |
|---|---|---|
| TK-01 | Create, view, edit, archive projects | MUST |
| TK-02 | Create, view, edit, complete, safely archive/delete tasks | MUST |
| TK-03 | Assign task to project or leave unassigned | MUST |
| TK-04 | Todo, In Progress, Completed statuses | MUST |
| TK-05 | Low, Medium, High priorities | MUST |
| TK-06 | Optional due dates and descriptions | MUST |
| TK-07 | Unassigned tasks appear in Inbox | MUST |
| TK-08 | Derive project progress from tasks | MUST |
| TK-09 | Filter by project, status, priority, due date | SHOULD |
| TK-10 | Completed task history | MUST |
| TK-11 | Recurring tasks and subtasks | COULD |

## 5. Finance

| ID | Requirement | Priority |
|---|---|---|
| FN-01 | Create, edit, deactivate, view accounts | MUST |
| FN-02 | Cash, Bank, E-Wallet account types | MUST |
| FN-03 | Opening balance per account | MUST |
| FN-04 | Create/edit/void income transactions | MUST |
| FN-05 | Create/edit/void expense transactions | MUST |
| FN-06 | Transfer between two accounts | MUST |
| FN-07 | Custom income/expense categories | MUST |
| FN-08 | Calculate balances from opening balance and entries | MUST |
| FN-09 | Transaction history and filters | MUST |
| FN-10 | Weekly, monthly, custom budgets | MUST |
| FN-11 | Budget allocations by expense category | MUST |
| FN-12 | Calculate usage from expense transactions only | MUST |
| FN-13 | Monthly/selected-period summary | SHOULD |
| FN-14 | Export transactions to CSV | SHOULD |
| FN-15 | Recurring transactions and savings goals | COULD |
| FN-16 | Multi-currency and FX | COULD |

## 6. Settings & data management

| ID | Requirement | Priority |
|---|---|---|
| ST-01 | IDR as MVP currency | MUST |
| ST-02 | Manual backup | MUST |
| ST-03 | Restore valid backup after confirmation | MUST |
| ST-04 | Validate backup version before restore | MUST |
| ST-05 | Appearance preferences | SHOULD |
| ST-06 | Data export | SHOULD |

## 7. Non-functional requirements

### Reliability & integrity
- NFR-01: All financial mutations are atomic.
- NFR-02: SQLite foreign-key enforcement is enabled.
- NFR-03: Every schema change uses versioned migrations.
- NFR-04: Failed writes leave no partial state.
- NFR-05: Backup/restore validates integrity before replacing live data.

### Security & privacy
- NFR-06: Personal data remains on local device in MVP.
- NFR-07: No telemetry or external upload by default.
- NFR-08: Database and backups live in an app-specific user data directory.
- NFR-09: Avoid logging sensitive financial descriptions or full transaction payloads.

### Performance & maintainability
- NFR-10: Common CRUD interactions should feel responsive on typical modern Windows PC.
- NFR-11: Index common date, foreign-key, status, and account queries.
- NFR-12: Dashboard aggregates efficiently without loading all history.
- NFR-13: Domain logic is testable independently from UI.
- NFR-14: Use TypeScript types for frontend command contracts.
- NFR-15: Explicit module boundaries and no circular dependencies.
- NFR-16: Reproducible development and build instructions.
