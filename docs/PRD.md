# Product Requirements Document (PRD)

**Product:** PersonalOS  
**Version:** 0.3  
**Date:** 2026-12-29  
**Status:** Requirements baseline for MVP implementation

## 1. Product vision
PersonalOS is a minimalist Windows desktop application that provides one local workspace to manage personal productivity, physical activity, and financial health.

It helps the user answer:
- What should I do today?
- How am I progressing this week?
- What physical activities have I completed?
- What is the current state of my accounts and spending?

PersonalOS is a personal command center, not a full enterprise project-management, fitness coaching, or accounting platform.

## 2. Problem
Personal activity data is often split across separate tools. This makes daily planning and weekly self-review harder. PersonalOS reduces this fragmentation through dedicated domain modules and an aggregated dashboard.

## 3. Target user
- One individual using a Windows desktop.
- No public registration, multi-user access, or role management in MVP.
- Core application remains useful offline.
- Default locale assumptions: Indonesian user, IDR currency, local date/time.

## 4. Goals
1. Centralize workout, task, and finance records.
2. Make daily planning and weekly review quick.
3. Preserve data reliably on the user's device.
4. Provide accurate balances and budget calculations.
5. Keep the interface minimal and low-friction.

## 5. Non-goals
- Cloud synchronization or web/mobile clients.
- Multi-user authentication and permissions.
- Bank API integration or automatic imports.
- Wearable/device integrations.
- AI assistant or automated recommendations.
- Social features or public profiles.
- Advanced accounting, tax, investment, or debt-management workflows.
- Multi-currency conversion.
- Complex dependencies, Gantt charts, or team collaboration.
- Automatic/scheduled backups.

## 6. Product modules

### Dashboard
- Daily overview and weekly summary.
- Task progress and overdue task count.
- Recent workout activity.
- Finance overview: total account balance, income, expenses, selected budget status.
- Quick actions to create task, workout, or transaction.
- Read-oriented aggregation layer; it does not own or duplicate domain records.

### Workout
One unified Workout area with filters/tabs for:
- Strength training: sessions, exercises, sets, reps, optional load.
- General fitness: activity type, duration, optional distance/calories.
Both appear in a common history.

### Tasks
- Projects group related tasks.
- Tasks may be unassigned and appear in Inbox.
- Tasks have status, priority, optional due date and description.
- Projects can be active, completed, or archived.
- Archiving a project preserves its tasks and history.

### Finance
- Multiple accounts: cash, bank, e-wallet, other.
- Income, expense, and transfer transactions.
- Customizable income/expense categories.
- Account balances, transaction history, and filters.
- Flexible-period budgets: weekly, monthly, or custom date ranges.
- Budget allocations by expense category.
- IDR only in MVP.

### Settings & data management
- IDR default currency.
- Manual database backup and validated restore.
- Basic app preferences and app version.

## 7. User journeys

### Daily start
1. Open PersonalOS.
2. Dashboard displays today's tasks, workout context, and finance snapshot.
3. Navigate to a module or use a quick action.

### Record a workout
1. Open Workout and create a session/activity.
2. Select activity type.
3. For strength, add exercises and sets.
4. For general fitness, enter duration and optional distance/calories.
5. Save and verify the unified history and dashboard.

### Manage a project
1. Create a project.
2. Add tasks with priority, status, and optional due date.
3. Update tasks as work progresses.
4. Project progress is derived from non-archived tasks.
5. Archive completed/inactive projects without losing task history.

### Record a financial transaction
1. Select income, expense, or transfer.
2. Enter positive amount, date, account(s), category where applicable, and optional note.
3. System validates and saves atomically.
4. Account balances and budget usage update from entries.

### Weekly review
1. Open the current week's overview.
2. Review completed tasks, workout activity, and financial movement.
3. Navigate to source modules for details.

## 8. Success criteria
The user can reliably record/review both workout types, organize project tasks, maintain multiple IDR accounts and transactions, create flexible-period budgets, review daily/weekly summaries, and manually back up/restores data.

## 9. UX principles
- Minimalist layout and clear hierarchy.
- Consistent navigation across modules.
- Clear empty states and inline validation.
- Common actions require few steps.
- Destructive actions require confirmation and explain consequences.
- Consistent date/currency display.
- Never hide data-integrity errors behind generic success messages.
