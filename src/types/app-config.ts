export interface AppConfig {
  refreshIntervalMinutes: number;
  localApiEnabled: boolean;
  localApiPort: number;
  codexProviderEnabled: boolean;
}

export const DEFAULT_APP_CONFIG: AppConfig = {
  refreshIntervalMinutes: 5,
  localApiEnabled: true,
  localApiPort: 6736,
  codexProviderEnabled: true,
};
