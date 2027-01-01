# System Rules & Business Flows

**Version:** 0.3

This is the source of truth for MVP behavior. If UI copy conflicts with these rules, these rules take precedence.

## 1. Shared rules
1. The app is single-user and local-first.
2. Store instants as UTC; store date-only values as ISO YYYY-MM-DD.
3. Render dates in the user's local timezone.
4. Validate required fields in application/domain layer, not only in UI.
5. Integer SQLite primary keys are sufficient for the local single-user MVP.
6. Archive/deactivate records where deletion could break history.
7. Multi-row writes must use a database transaction.

## 2. Workout rules

### Unified activity model
- A workout session has session date, activity type, optional title/notes, and optional duration.
- Strength sessions contain workout exercises; each references an exercise-library item and may contain multiple sets.
- Each set has positive set number, optional positive reps, optional non-negative load, and completion state.
- General fitness activities (running, cycling, walking, swimming, mobility, other) are recorded as sessions without requiring strength exercise/set rows.
- Duration is whole minutes; distance integer meters; load integer grams (UI displays kg); calories optional manually entered whole kcal.
- Unified history supports filtering by type and date range.

### Validation
- Session date is required.
- Duration, if provided, must be greater than zero.
- Distance, if provided, must be greater than zero.
- Reps, if provided, must be a positive integer.
- Load cannot be negative.
- Exercise names cannot be blank.
- Deleting a session removes child exercise/set rows atomically after confirmation.

## 3. Tasks and projects

### Status
- Task: todo, in_progress, completed.
- Project: active, completed, archived.
- Priority: low, medium, high.

### Assignment
- A task may reference one project or no project.
- Unassigned tasks appear in Inbox.
- New tasks cannot be assigned to archived projects.
- Existing tasks remain visible when their project is archived.
- A task attached to an archived project cannot be reassigned directly to another project while the source project remains archived. The user must first restore the project or explicitly move the task to Inbox.
- Moving a task to Inbox is an explicit reassignment; archiving a project never silently changes task project_id values.

### Progress
- Project progress = completed non-archived tasks / all non-archived tasks.
- If there are zero non-archived tasks, progress is 0%.
- Project completion is user-controlled, not automatically set solely by progress.

### Archive and restore behavior
- Archiving a project preserves the project and all its tasks; it does not archive child tasks automatically.
- A project can only transition to archived from active or completed. Attempting to archive an already archived project is rejected and must not change archived_at.
- Restoring a project always returns it to active. This is intentional: project completion is user-controlled, and restoration reopens the project for work. If it was completed before archival, the user may explicitly mark it completed again.
- Archived projects are hidden by default but accessible with an archive filter.
- Task archive is independent from project archive. Archiving a task preserves its status and completion timestamp.
- A task can only transition to archived once. Attempting to archive an already archived task is rejected and must not change archived_at.
- Restoring a task clears archived_at and preserves its prior task status and completed_at.
- Archived tasks cannot change status until restored.
- Permanent project deletion is out of MVP.
- Task deletion requires confirmation; archive/soft-delete is preferred if retaining history.

### Dates
- Due dates are optional.
- Overdue means due date is before today's local date and task is not completed or archived.
- Completed tasks may retain due dates.

### Application and persistence invariants
- Application services own use-case orchestration: load records, validate related-record state, invoke domain transitions, persist changes, and return application DTOs.
- Domain types and rules must not depend on Tauri, rusqlite, SQLite rows, or frontend DTOs.
- Repository operations map between database records and domain types; repositories do not own business lifecycle policy.
- Project/task writes must persist the domain transition atomically. Multi-record operations, if introduced, must use one SQLite transaction.
- Missing records, invalid domain transitions, and database failures must remain distinguishable in typed application errors before being mapped to safe command errors.
- Project progress and overdue state are derived values; do not persist duplicate copies.

## 4. Finance rules

### Currency and amount
- MVP supports IDR only.
- Persist monetary values as integer rupiah; never floating point.
- Transaction amount must be greater than zero.
- Opening balance may be positive, zero, or negative if explicitly entered.
- No FX conversion or cross-currency transfer in MVP.

### Accounts
- Types: cash, bank, e_wallet, other.
- Balance = opening balance + sum of signed account entries.
- Balance is derived, not separately editable.
- Deactivating an account prevents new transactions but preserves history.
- Accounts with historical entries cannot be hard-deleted in MVP.
- New transactions cannot use inactive accounts unless reactivated.

### Categories
- Type is income or expense.
- Income must use income category; expense must use expense category.
- Transfers do not use income/expense categories.
- Referenced categories cannot be hard-deleted; they can be archived.

### Transactions
- Types: income, expense, transfer.
- Each transaction has positive amount, date, optional description, and relevant account/category references.
- Income: one positive account entry.
- Expense: one negative account entry.
- Transfer: exactly two entries, one negative from source and one positive to destination; magnitudes match.
- Transfer source and destination must differ.
- Transfer is not income or expense; it does not affect budgets.
- Header and entries are written atomically.
- Editing updates header and entries atomically.
- Delete/void removes or reverses entries atomically. If hard delete is used, require confirmation and delete related rows in one transaction.
- A transfer may never persist with only one side.

### Budgets
- Period types: weekly, monthly, custom.
- Every budget has start/end dates; end must be on or after start.
- Weekly/monthly periods calculate explicit boundaries and persist actual dates.
- Custom periods use user-selected boundaries.
- A budget contains one or more category allocations.
- Budget categories must be expense categories.
- A category appears at most once per budget.
- Usage = sum of expense transaction amounts for category within inclusive date range.
- Transfers and income are excluded.
- Limit must be greater than zero.
- MVP displays over-budget state but does not automatically block spending.
- Overlapping budgets are separate planning views; dashboard identifies selected budget and never combines overlapping totals.

## 5. Dashboard rules

### Daily overview
- Use local calendar date.
- Show tasks due today, tasks completed today, overdue count.
- Show workout sessions recorded today.
- Show current account balances.
- Show today's financial transactions separately from period totals.

### Weekly overview
- Week is Monday through Sunday using local date boundaries.
- Show tasks completed during week.
- Show workout count and total duration.
- Show income, expenses, and net cash movement.
- Show selected budget category usage; do not add overlapping budget totals.
- Metrics derive from source records; dashboard stores no duplicate business data.

## 6. Backup and restore
- MVP backup is manual.
- Backup includes SQLite database and manifest with app/schema version and creation timestamp.
- Use SQLite online backup or safely close/checkpoint before copying; never naïvely copy a live database while writes may be active.
- Restore validates file type, manifest, schema compatibility, and SQLite integrity (PRAGMA integrity_check) before replacing live data.
- Create safety backup of current database before restore.
- Restore requires explicit confirmation and exclusive application access.
- Failed restore leaves current database intact.
- Backup/restore never uploads data externally.

## 7. Error and empty states
- Validation errors identify field and reason.
- Database errors are actionable without secrets or stack traces.
- Empty modules provide a clear first action.
- Failed save must not show success.
- Failed restore must not replace live database.
