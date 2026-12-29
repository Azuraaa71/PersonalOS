export interface AppStatus {
  appVersion: string;
  databasePath: string;
  schemaVersion: number;
  lastStartedAtEpochSeconds: number;
}
