export type ApiRequestOptions = {
  method?: string;
  headers?: Record<string, string>;
  body?: string;
};

type ElectronApiResponse = {
  status: number;
  contentType: string;
  body: string;
};

export type ElectronBridge = {
  isElectron: boolean;
  minimize: () => Promise<void>;
  maximize: () => Promise<boolean>;
  close: () => Promise<void>;
  isMaximized: () => Promise<boolean>;
  onWindowStateChanged?: (
    callback: (state: { maximized: boolean; fullscreen: boolean }) => void,
  ) => () => void;
  apiRequest?: (
    url: string,
    options?: ApiRequestOptions,
  ) => Promise<ElectronApiResponse>;
  locateDatabase?: () => Promise<string | null>;
};

export function getElectronAPI(): ElectronBridge | undefined {
  if (typeof window === "undefined") return undefined;
  return (window as Window & { electron?: ElectronBridge }).electron;
}
