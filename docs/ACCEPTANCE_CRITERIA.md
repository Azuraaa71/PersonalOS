# MVP Acceptance Criteria & Test Scenarios

**Version:** 0.3

A feature is not complete because its screen renders. It must satisfy behavior, persistence, and failure-path expectations.

## 1. Application shell
- [ ] App launches on supported Windows environment.
- [ ] Navigation reaches all MVP modules.
- [ ] Empty/loading/error states are understandable.
- [ ] Closing and reopening app preserves committed data.

## 2. Workout
- [ ] Create strength session with multiple exercises and sets.
- [ ] Edit and delete a session.
- [ ] Create running/cycling/walking or other general activity without sets/reps.
- [ ] See both activity types in one history.
- [ ] Invalid duration, reps, distance, and load are rejected.
- [ ] Session deletion removes child rows consistently.
- [ ] Dashboard reflects saved activity.

## 3. Tasks
- [ ] Create, edit, complete, archive task.
- [ ] Create and archive project.
- [ ] Assign task to project or leave unassigned.
- [ ] Unassigned tasks appear in Inbox.
- [ ] Archiving project preserves all tasks.
- [ ] Archived projects hidden from default active list.
- [ ] Project progress handles zero tasks and completed tasks correctly.
- [ ] Overdue count excludes completed tasks.

## 4. Finance
- [ ] Create and deactivate accounts.
- [ ] Create income and expense categories.
- [ ] Income increases exactly one account balance.
- [ ] Expense decreases exactly one account balance.
- [ ] Transfer decreases source and increases destination by same amount.
- [ ] Transfer excluded from income, expense, budget spending.
- [ ] Transfer failure rolls back both entries.
- [ ] Editing transaction updates balances exactly once.
- [ ] Deleting/voiding transaction reverses effect exactly once.
- [ ] Inactive accounts cannot be used for new transactions.
- [ ] Budget usage includes only expenses in inclusive date range/category.
- [ ] Over-budget state is displayed; spending is not silently blocked.
- [ ] No money calculation uses floating point.

## 5. Dashboard
- [ ] Daily overview uses local calendar date.
- [ ] Weekly overview uses Monday–Sunday.
- [ ] Completed tasks, workout duration/count, income, expenses, net movement match source records.
- [ ] Dashboard does not double-count transfers.
- [ ] Dashboard refreshes after domain mutations.

## 6. Backup & restore
- [ ] User can create manual backup.
- [ ] Backup includes manifest and database.
- [ ] Invalid/corrupt backup is rejected.
- [ ] Restore creates safety backup first.
- [ ] Failed restore leaves current database intact.
- [ ] Successful restore recovers expected records and balances.

## 7. Release readiness
- [ ] Formatting, lint, type-check, tests, and production build pass.
- [ ] No known critical/high data-loss defects remain.
- [ ] Windows installer can install and launch application.
- [ ] User data is outside install directory.
- [ ] README explains development, build, backup behavior.
