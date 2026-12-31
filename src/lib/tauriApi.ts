import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { open } from "@tauri-apps/plugin-dialog";
import { openUrl } from "@tauri-apps/plugin-opener";
import type {
  AgentSkillTarget,
  BatchConversionSummary,
  ConversionRequest,
  EngineStatus,
  FileInspection,
  FilePreview,
  OsMenuStatus,
  PlatformInfo,
  PortableStatus,
} from "../types";

export function isTauriRuntime(): boolean {
  return typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;
}

export async function inspectFiles(paths: string[]): Promise<FileInspection[]> {
  if (!isTauriRuntime()) return [];
  return invoke<FileInspection[]>("inspect_files", { paths });
}

export async function convertFiles(
  request: ConversionRequest
): Promise<BatchConversionSummary> {
  return invoke<BatchConversionSummary>("convert_files", { request });
}

export async function cancelConversion(): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("cancel_conversion");
}

export async function readFilePreview(path: string): Promise<FilePreview> {
  return invoke<FilePreview>("read_file_preview", { path });
}

export async function getEngineStatuses(): Promise<EngineStatus[]> {
  if (!isTauriRuntime()) return [];
  return invoke<EngineStatus[]>("get_engine_statuses");
}

export async function rescanEngines(): Promise<EngineStatus[]> {
  if (!isTauriRuntime()) return [];
  return invoke<EngineStatus[]>("rescan_engines");
}

export async function getOsMenuStatus(): Promise<OsMenuStatus> {
  if (!isTauriRuntime()) {
    return {
      platform: "web-preview",
      installed: false,
      supportedTargets: ["Windows Explorer", "macOS Finder", "Linux Dolphin/Nautilus/Nemo/Thunar"],
      details: "Run inside the Reforma desktop app to toggle OS right-click menus.",
      requiresAdmin: false,
      installedPaths: [],
    };
  }
  return invoke<OsMenuStatus>("get_os_menu_status");
}

export async function installOsMenu(): Promise<OsMenuStatus> {
  return invoke<OsMenuStatus>("install_os_menu");
}

export async function uninstallOsMenu(): Promise<OsMenuStatus> {
  return invoke<OsMenuStatus>("uninstall_os_menu");
}

export async function getPortableStatus(): Promise<PortableStatus> {
  if (!isTauriRuntime()) {
    return { isPortable: false, dataDir: "", markerPath: "reforma.portable" };
  }
  return invoke<PortableStatus>("get_portable_status");
}

export async function detectAgentSkills(): Promise<AgentSkillTarget[]> {
  if (!isTauriRuntime()) return [];
  return invoke<AgentSkillTarget[]>("detect_agent_skills");
}

export async function installAgentSkill(targetId: string): Promise<AgentSkillTarget[]> {
  return invoke<AgentSkillTarget[]>("install_agent_skill", { targetId });
}

export async function uninstallAgentSkill(targetId: string): Promise<AgentSkillTarget[]> {
  return invoke<AgentSkillTarget[]>("uninstall_agent_skill", { targetId });
}

export async function consumePendingFiles(windowLabel: string): Promise<string[]> {
  if (!isTauriRuntime()) return [];
  return invoke<string[]>("consume_pending_files", { windowLabel });
}

export async function openStudioWithFiles(files: string[]): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("open_studio_with_files", { files });
}

export async function hideQuickHud(): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("hide_quick_hud");
}

export async function revealInFolder(path: string): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("reveal_in_folder", { path });
}

export async function getPlatformInfo(): Promise<PlatformInfo> {
  if (!isTauriRuntime()) {
    return { os: "windows", arch: "x86_64", version: "0.2.0", shortcut: "Ctrl+Alt+R" };
  }
  return invoke<PlatformInfo>("get_platform_info");
}

export async function setWindowTheme(theme: "system" | "light" | "dark"): Promise<void> {
  if (!isTauriRuntime()) return;
  return invoke<void>("set_window_theme", { theme });
}

export async function pickFilesDialog(): Promise<string[]> {
  if (!isTauriRuntime()) return [];
  const selected = await open({
    multiple: true,
    title: "Select files to convert locally",
    filters: [
      {
        name: "All Supported Files",
        extensions: [
          "png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff", "tif", "ico", "svg", "qoi",
          "pdf", "md", "markdown", "html", "htm", "txt", "docx", "doc", "odt", "rtf", "epub", "pptx", "ppt", "odp",
          "csv", "json", "yaml", "yml", "toml", "xlsx", "xls", "ods",
          "srt", "vtt", "ass", "ssa", "zip", "cbz",
        ],
      },
      {
        name: "Images & Vector",
        extensions: ["png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff", "ico", "svg", "qoi"],
      },
      {
        name: "Documents, PDF & E-Books",
        extensions: ["pdf", "md", "html", "txt", "docx", "doc", "odt", "rtf", "epub", "pptx", "ppt"],
      },
      {
        name: "Data, Subtitles & Archives",
        extensions: ["csv", "json", "yaml", "yml", "toml", "xlsx", "xls", "ods", "srt", "vtt", "ass", "ssa", "zip", "cbz"],
      },
    ],
  });
  if (!selected) return [];
  return Array.isArray(selected) ? selected : [selected];
}

export async function pickOutputFolderDialog(): Promise<string | null> {
  if (!isTauriRuntime()) return null;
  const selected = await open({
    directory: true,
    multiple: false,
    title: "Choose output folder",
  });
  return typeof selected === "string" ? selected : null;
}

export async function openExternalUrl(url: string): Promise<void> {
  if (isTauriRuntime()) {
    await openUrl(url);
  } else {
    window.open(url, "_blank", "noopener,noreferrer");
  }
}

export async function subscribeNativeDrop(
  onEnter: () => void,
  onLeave: () => void,
  onDrop: (paths: string[]) => void
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  const webview = getCurrentWebview();
  return webview.onDragDropEvent((event) => {
    if (event.payload.type === "over" || event.payload.type === "enter") {
      onEnter();
    } else if (event.payload.type === "leave") {
      onLeave();
    } else if (event.payload.type === "drop") {
      onLeave();
      if (event.payload.paths.length > 0) {
        onDrop(event.payload.paths);
      }
    }
  });
}

export async function subscribeEvent<T>(
  eventName: string,
  handler: (payload: T) => void
): Promise<UnlistenFn> {
  if (!isTauriRuntime()) return () => {};
  return listen<T>(eventName, (event) => handler(event.payload));
}
