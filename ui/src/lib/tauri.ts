import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import type {
  Blueprint,
  BuildResult,
  CapturedRequest,
  CookieEntry,
  FeedPage,
  HealthReport,
  MediaDetails,
  MediaEntry,
  PickedElement,
  RepoServerStatus,
  RepoStatus,
  SiteDetectionReport,
  SourceExportResult,
  TargetFormat,
  ToolchainReport,
  VideoSource,
} from '../types/blueprint';

export function isTauriEnv(): boolean {
  return typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;
}

async function tauriInvoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  if (!isTauriEnv()) {
    throw new Error(`Desktop runtime not active (called ${cmd}). Open XStudio.exe to use native features.`);
  }
  return invoke<T>(cmd, args);
}

export async function listenEvent<T>(
  eventName: string,
  handler: (payload: T) => void,
): Promise<() => void> {
  if (!isTauriEnv()) {
    return () => {};
  }
  return listen<T>(eventName, (event) => handler(event.payload));
}

export const studioApi = {
  checkToolchain: async (): Promise<ToolchainReport> => {
    if (!isTauriEnv()) {
      return {
        readyForApk: false,
        readyForAdb: false,
        defaultToolchainDir: '%LOCALAPPDATA%\\XStudio\\toolchain',
        java: { name: 'JDK (Java 17+)', found: true, version: 'Browser Preview Mode' },
        keytool: { name: 'keytool', found: true },
        androidSdk: { name: 'Android SDK', found: false, hint: 'Run desktop Tauri app to inspect local SDK' },
        apksigner: { name: 'apksigner', found: false },
        gradle: { name: 'Gradle', found: false },
        adb: { name: 'ADB (platform-tools)', found: false },
      };
    }
    return tauriInvoke<ToolchainReport>('check_toolchain');
  },

  validateBlueprint: (blueprint: Blueprint) =>
    tauriInvoke<{ valid: boolean; issues: Array<{ severity: string; path: string; message: string }> }>(
      'validate_blueprint',
      { blueprint },
    ),

  runHealthCheck: (blueprint: Blueprint, query: string, cookies: CookieEntry[]) =>
    tauriInvoke<HealthReport>('run_health_check', { blueprint, query, cookies }),

  previewStage: (
    blueprint: Blueprint,
    stage: 'popular' | 'latest' | 'search' | 'details' | 'entries' | 'content',
    target: string | null,
    page: number,
    cookies: CookieEntry[],
  ) =>
    tauriInvoke<
      | FeedPage
      | MediaDetails
      | MediaEntry[]
      | { servers: Array<{ name: string; url: string }>; videos: VideoSource[] }
      | Array<{ index: number; imageUrl: string }>
      | { html: string; text: string }
    >('preview_stage', { blueprint, stage, target, page, cookies }),

  generateCodePreview: (blueprint: Blueprint, target: TargetFormat) =>
    tauriInvoke<{ kind: 'kotlin' | 'js'; files: Record<string, string> }>('generate_code_preview', {
      blueprint,
      target,
    }),

  buildExtension: (blueprint: Blueprint, target: TargetFormat, release: boolean, iconOverride?: string) =>
    tauriInvoke<BuildResult>('build_extension', { blueprint, target, release, iconOverride }),

  adbDevices: () => tauriInvoke<string[]>('adb_devices'),

  adbInstall: (apkPath: string, serial?: string) =>
    tauriInvoke<string>('adb_install', { apkPath, serial }),

  // Embedded Target WebView2 controls (with 4GB RAM lazy load & hibernate!)
  openTargetBrowser: (
    url: string,
    bounds: { x: number; y: number; width: number; height: number },
    userAgent?: string,
    popout?: boolean,
  ) => tauriInvoke<void>('open_target_browser', { url, bounds, userAgent, popout }),

  resizeTargetBrowser: (bounds: { x: number; y: number; width: number; height: number }) =>
    tauriInvoke<void>('resize_target_browser', { bounds }),

  navigateTargetBrowser: (url: string) => tauriInvoke<void>('navigate_target_browser', { url }),
  browserBack: () => tauriInvoke<void>('target_browser_back'),
  browserForward: () => tauriInvoke<void>('target_browser_forward'),
  browserReload: () => tauriInvoke<void>('target_browser_reload'),
  closeTargetBrowser: () => tauriInvoke<void>('close_target_browser'),

  setPickerMode: (enabled: boolean, targetField: string) =>
    tauriInvoke<void>('set_picker_mode', { enabled, targetField }),

  syncBrowserSession: (url: string) =>
    tauriInvoke<{ cookies: CookieEntry[]; userAgent: string }>('sync_browser_session', { url }),

  autoDetectSite: (url: string, userAgent: string | null, cookies: CookieEntry[]) =>
    tauriInvoke<SiteDetectionReport>('auto_detect_site', { url, userAgent, cookies }),

  getRepoStatus: async (): Promise<RepoStatus> => {
    if (!isTauriEnv()) {
      return {
        repoDir: '%LOCALAPPDATA%\\XStudio\\dist\\repo',
        indexMinJsonPath: '%LOCALAPPDATA%\\XStudio\\dist\\repo\\index.min.json',
        pluginsMinJsonPath: '%LOCALAPPDATA%\\XStudio\\dist\\repo\\plugins.min.json',
        apkEntries: [],
        lnreaderEntries: [],
      };
    }
    return tauriInvoke<RepoStatus>('get_repo_status');
  },

  removeRepoEntry: (pkgOrId: string) =>
    tauriInvoke<RepoStatus>('remove_repo_entry', { pkgOrId }),

  readRepoIndexJson: (kind: 'apk' | 'plugins') =>
    tauriInvoke<string>('read_repo_index_json', { kind }),

  exportGeneratedSource: (blueprint: Blueprint, target: TargetFormat, destDir?: string) =>
    tauriInvoke<SourceExportResult>('export_generated_source', { blueprint, target, destDir }),

  openFolder: (path: string) => tauriInvoke<void>('open_folder', { path }),

  startRepoServer: (port?: number) =>
    tauriInvoke<RepoServerStatus>('start_repo_server', { port }),

  stopRepoServer: () => tauriInvoke<RepoServerStatus>('stop_repo_server'),

  getRepoServerStatus: () => tauriInvoke<RepoServerStatus>('get_repo_server_status'),
};

export type { PickedElement, CapturedRequest };
