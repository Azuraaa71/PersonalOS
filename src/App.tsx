import { useEffect, useState } from "react";
import { getAppStatus } from "./shared/lib/tauri";
import type { AppStatus } from "./shared/types/app";

type SectionId = "dashboard" | "workout" | "tasks" | "finance" | "settings";

const navigation: Array<{
  id: SectionId;
  label: string;
  symbol: string;
}> = [
  { id: "dashboard", label: "Dashboard", symbol: "⌂" },
  { id: "workout", label: "Workout", symbol: "↗" },
  { id: "tasks", label: "Tasks", symbol: "☷" },
  { id: "finance", label: "Finance", symbol: "◈" },
  { id: "settings", label: "Settings", symbol: "⚙" },
];

const sectionCopy: Record<SectionId, { eyebrow: string; title: string; description: string }> = {
  dashboard: {
    eyebrow: "PERSONAL WORKSPACE",
    title: "Your day, in one place.",
    description: "A calm overview of your tasks, training, and finances will live here.",
  },
  workout: {
    eyebrow: "MOVEMENT & TRAINING",
    title: "Workout",
    description: "Strength sessions and general fitness activities will share one training history.",
  },
  tasks: {
    eyebrow: "FOCUS & EXECUTION",
    title: "Tasks",
    description: "Projects, your inbox, priorities, and due dates will be managed here.",
  },
  finance: {
    eyebrow: "MONEY MANAGEMENT",
    title: "Finance",
    description: "Accounts, transactions, transfers, and flexible budgets will be managed here.",
  },
  settings: {
    eyebrow: "APP PREFERENCES",
    title: "Settings",
    description: "Application information and local data management will be available here.",
  },
};

function App() {
  const [activeSection, setActiveSection] = useState<SectionId>("dashboard");
  const [appStatus, setAppStatus] = useState<AppStatus | null>(null);
  const [statusError, setStatusError] = useState<string | null>(null);

  useEffect(() => {
    let isMounted = true;

    getAppStatus()
      .then((status) => {
        if (isMounted) {
          setAppStatus(status);
          setStatusError(null);
        }
      })
      .catch((error: unknown) => {
        if (isMounted) {
          setStatusError(
            error instanceof Error
              ? error.message
              : "PersonalOS could not connect to its local application backend.",
          );
        }
      });

    return () => {
      isMounted = false;
    };
  }, []);

  const activeCopy = sectionCopy[activeSection];

  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <div className="brand-mark">P</div>
          <div>
            <p className="brand-name">PersonalOS</p>
            <p className="brand-caption">PERSONAL COMMAND CENTER</p>
          </div>
        </div>

        <div className="sidebar-section-label">WORKSPACE</div>
        <nav className="primary-nav" aria-label="Main navigation">
          {navigation.map((item) => (
            <button
              className={`nav-item ${activeSection === item.id ? "active" : ""}`}
              key={item.id}
              onClick={() => setActiveSection(item.id)}
              type="button"
              aria-current={activeSection === item.id ? "page" : undefined}
            >
              <span className="nav-symbol" aria-hidden="true">{item.symbol}</span>
              <span>{item.label}</span>
              {activeSection === item.id && <span className="active-indicator" />}
            </button>
          ))}
        </nav>

        <div className="sidebar-bottom">
          <div className="local-status">
            <span className={`status-dot ${statusError ? "error" : appStatus ? "ready" : ""}`} />
            <div>
              <p className="local-status-title">
                {statusError ? "Backend unavailable" : appStatus ? "Local database ready" : "Connecting…"}
              </p>
              <p className="local-status-caption">LOCAL-FIRST · OFFLINE</p>
            </div>
          </div>
          <p className="sidebar-version">PersonalOS {appStatus?.appVersion ?? "0.1.0"}</p>
        </div>
      </aside>

      <main className="main-panel">
        <header className="topbar">
          <div className="breadcrumb">PersonalOS <span>/</span> {activeCopy.title}</div>
          <div className="topbar-meta">
            <span className="privacy-label"><span aria-hidden="true">●</span> Data stays on this device</span>
          </div>
        </header>

        <section className="page-content">
          <div className="page-heading">
            <p className="eyebrow">{activeCopy.eyebrow}</p>
            <h1>{activeCopy.title}</h1>
            <p className="page-description">{activeCopy.description}</p>
          </div>

          {activeSection === "dashboard" ? (
            <div className="foundation-card">
              <div className="foundation-icon" aria-hidden="true">✳</div>
              <div className="foundation-copy">
                <p className="foundation-label">MILESTONE 01 · FOUNDATION</p>
                <h2>The workspace is taking shape.</h2>
                <p>
                  The desktop shell and local database foundation are being established first.
                  Domain features will be added in small, testable slices.
                </p>
              </div>
              <div className="foundation-state">
                <span className={`status-dot ${statusError ? "error" : appStatus ? "ready" : ""}`} />
                {statusError ? "Needs attention" : appStatus ? "Connected" : "Initializing"}
              </div>
            </div>
          ) : (
            <div className="module-placeholder">
              <span className="placeholder-symbol" aria-hidden="true">
                {navigation.find((item) => item.id === activeSection)?.symbol}
              </span>
              <h2>{activeCopy.title} is on the roadmap.</h2>
              <p>This module will be implemented in its planned milestone. No placeholder data is being presented as real user data.</p>
            </div>
          )}

          {statusError && (
            <div className="error-panel" role="alert">
              <strong>Could not read application status</strong>
              <p>{statusError}</p>
              <span>Run PersonalOS through the Tauri desktop command, not the browser-only preview.</span>
            </div>
          )}

          {activeSection === "settings" && appStatus && (
            <div className="system-details">
              <p className="system-details-title">SYSTEM INFORMATION</p>
              <dl>
                <div><dt>Application version</dt><dd>{appStatus.appVersion}</dd></div>
                <div><dt>Database schema</dt><dd>v{appStatus.schemaVersion}</dd></div>
                <div><dt>Database location</dt><dd className="database-path">{appStatus.databasePath}</dd></div>
              </dl>
            </div>
          )}
        </section>
      </main>
    </div>
  );
}

export default App;
