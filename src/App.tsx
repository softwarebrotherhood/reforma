import React, { useEffect, useMemo, useState } from "react";
import {
  ArrowLeftRight,
  Coffee,
  Cpu,
  Moon,
  MousePointerClick,
  PanelRight,
  Settings,
  Star,
  Sun,
} from "lucide-react";
import type {
  AgentSkillTarget,
  BatchConversionSummary,
  ConversionOptions,
  ConversionPreset,
  EngineStatus,
  FileInspection,
  FilePreview,
  OsMenuStatus,
  PlatformInfo,
  PortableStatus,
  RecentConversionEntry,
} from "./types";
import { DEFAULT_OPTIONS } from "./types";
import { computeBatchTargets, reorderList } from "./lib/formatUtils";
import {
  clearRecentHistory,
  dismissSupportPromptForever,
  DONATE_URL,
  getLastOutputDir,
  getRememberedTarget,
  GITHUB_REPO_URL,
  loadRecentHistory,
  recordConversionAndShouldPrompt,
  recordSummaryInHistory,
  rememberTargetForExtension,
  saveLastOutputDir,
  snoozeSupportPrompt,
} from "./lib/preferences";
import {
  cancelConversion,
  consumePendingFiles,
  convertFiles,
  detectAgentSkills,
  getEngineStatuses,
  getOsMenuStatus,
  getPlatformInfo,
  getPortableStatus,
  inspectFiles,
  installAgentSkill,
  installOsMenu,
  openExternalUrl,
  pickFilesDialog,
  pickOutputFolderDialog,
  readFilePreview,
  rescanEngines,
  revealInFolder,
  setWindowTheme,
  subscribeEvent,
  subscribeNativeDrop,
  uninstallAgentSkill,
  uninstallOsMenu,
} from "./lib/tauriApi";
import { BrandMark, type OsStyle, type ThemeMode } from "./components/NativeControls";
import { MorphPortal } from "./components/MorphPortal";
import { OptionsDrawer } from "./components/OptionsDrawer";
import { EngineHub } from "./components/EngineHub";
import { OsMenuSettings } from "./components/OsMenuSettings";
import { AppearanceSettings, type StylePreference } from "./components/AppearanceSettings";
import { QuickMorphHud } from "./components/QuickMorphHud";
import { ResultPreviewModal } from "./components/ResultPreviewModal";
import { SupportPromptModal } from "./components/SupportPromptModal";

type ActiveTab = "studio" | "engines" | "os-menu" | "settings";

function resolveNativeStyle(pref: StylePreference, platformOs: string): OsStyle {
  if (pref !== "auto") return pref;
  if (platformOs === "macos") return "apple";
  if (platformOs === "linux") return "adwaita";
  return "fluent";
}

function readStored<T extends string>(key: string, fallback: T): T {
  try {
    const val = localStorage.getItem(key);
    return (val as T) || fallback;
  } catch {
    return fallback;
  }
}

export const App: React.FC = () => {
  const isHudMode =
    typeof window !== "undefined" &&
    new URLSearchParams(window.location.search).get("mode") === "hud";

  const [platform, setPlatform] = useState<PlatformInfo>({
    os: "windows",
    arch: "x86_64",
    version: "0.2.0",
    shortcut: "Ctrl+Alt+R",
  });
  const [stylePref, setStylePref] = useState<StylePreference>(() =>
    readStored<StylePreference>("reforma.stylePref", "auto")
  );
  const [themeMode, setThemeMode] = useState<ThemeMode>(() =>
    readStored<ThemeMode>("reforma.themeMode", "system")
  );
  const [systemDark, setSystemDark] = useState<boolean>(() =>
    typeof window !== "undefined"
      ? window.matchMedia("(prefers-color-scheme: dark)").matches
      : false
  );

  useEffect(() => {
    getPlatformInfo().then(setPlatform).catch(() => {});

    const mq = window.matchMedia("(prefers-color-scheme: dark)");
    const onMqChange = (e: MediaQueryListEvent) => setSystemDark(e.matches);
    mq.addEventListener("change", onMqChange);

    const onStorage = (e: StorageEvent) => {
      if (e.key === "reforma.stylePref" && e.newValue) {
        setStylePref(e.newValue as StylePreference);
      }
      if (e.key === "reforma.themeMode" && e.newValue) {
        setThemeMode(e.newValue as ThemeMode);
      }
    };
    window.addEventListener("storage", onStorage);

    return () => {
      mq.removeEventListener("change", onMqChange);
      window.removeEventListener("storage", onStorage);
    };
  }, []);

  const resolvedStyle = resolveNativeStyle(stylePref, platform.os);
  const isDark = themeMode === "dark" || (themeMode === "system" && systemDark);

  useEffect(() => {
    const root = document.documentElement;
    root.setAttribute("data-os-style", resolvedStyle);
    root.classList.toggle("dark", isDark);
    try {
      localStorage.setItem("reforma.stylePref", stylePref);
      localStorage.setItem("reforma.themeMode", themeMode);
    } catch {
      // Ignore storage failures
    }
    void setWindowTheme(themeMode);
  }, [resolvedStyle, isDark, stylePref, themeMode]);

  if (isHudMode) {
    return <QuickMorphHud osStyle={resolvedStyle} />;
  }

  return (
    <DesktopShell
      platform={platform}
      stylePref={stylePref}
      resolvedStyle={resolvedStyle}
      onChangeStyle={setStylePref}
      themeMode={themeMode}
      isDark={isDark}
      onChangeTheme={setThemeMode}
    />
  );
};

interface DesktopShellProps {
  platform: PlatformInfo;
  stylePref: StylePreference;
  resolvedStyle: OsStyle;
  onChangeStyle: (pref: StylePreference) => void;
  themeMode: ThemeMode;
  isDark: boolean;
  onChangeTheme: (mode: ThemeMode) => void;
}

const DesktopShell: React.FC<DesktopShellProps> = ({
  platform,
  stylePref,
  resolvedStyle,
  onChangeStyle,
  themeMode,
  isDark,
  onChangeTheme,
}) => {
  const [tab, setTab] = useState<ActiveTab>("studio");
  const [showInspector, setShowInspector] = useState(true);
  const [files, setFiles] = useState<FileInspection[]>([]);
  const [selectedTarget, setSelectedTarget] = useState<string | null>(null);
  const [options, setOptions] = useState<ConversionOptions>(() => ({
    ...DEFAULT_OPTIONS,
    outputDir: getLastOutputDir(),
  }));
  const [isDragging, setIsDragging] = useState(false);
  const [isConverting, setIsConverting] = useState(false);
  const [lastSummary, setLastSummary] = useState<BatchConversionSummary | null>(null);
  const [recentHistory, setRecentHistory] = useState<RecentConversionEntry[]>(() =>
    loadRecentHistory()
  );
  const [activePreview, setActivePreview] = useState<FilePreview | null>(null);
  const [engines, setEngines] = useState<EngineStatus[]>([]);
  const [osMenu, setOsMenu] = useState<OsMenuStatus | null>(null);
  const [agentSkills, setAgentSkills] = useState<AgentSkillTarget[]>([]);
  const [portable, setPortable] = useState<PortableStatus | null>(null);
  const [showSupportPopup, setShowSupportPopup] = useState(false);

  const isApple = resolvedStyle === "apple";
  const isFluent = resolvedStyle === "fluent";
  const targets = useMemo(() => computeBatchTargets(files), [files]);

  // Automatically pick the user's remembered target format for this source extension (or best default)
  useEffect(() => {
    if (targets.length === 0) {
      setSelectedTarget(null);
      return;
    }
    const stillValid = targets.some((t) => t.format === selectedTarget && t.available);
    if (!stillValid) {
      const primaryExt = files[0]?.extension;
      const remembered = primaryExt ? getRememberedTarget(primaryExt) : null;
      const rememberedMatch = remembered
        ? targets.find((t) => t.format === remembered && t.available)
        : null;
      const firstAvail = rememberedMatch ?? targets.find((t) => t.available);
      setSelectedTarget(firstAvail ? firstAvail.format : null);
    }
  }, [targets, files]);

  const handleSelectTarget = (fmt: string) => {
    setSelectedTarget(fmt);
    if (files.length > 0) {
      const uniqueExts = new Set(files.map((f) => f.extension));
      if (uniqueExts.size === 1) {
        rememberTargetForExtension(files[0].extension, fmt);
      }
    }
  };

  const addFilePaths = async (paths: string[]) => {
    if (paths.length === 0) return;
    const inspected = await inspectFiles(paths);
    if (inspected.length === 0) return;
    setLastSummary(null);
    setTab("studio");
    setFiles((prev) => {
      const seen = new Set(prev.map((f) => f.path));
      return [...prev, ...inspected.filter((f) => !seen.has(f.path))];
    });
  };

  useEffect(() => {
    getEngineStatuses().then(setEngines).catch(() => {});
    getOsMenuStatus().then(setOsMenu).catch(() => {});
    detectAgentSkills().then(setAgentSkills).catch(() => {});
    getPortableStatus().then(setPortable).catch(() => {});
    consumePendingFiles("main").then(addFilePaths).catch(() => {});

    let unlistenDrop: (() => void) | undefined;
    let unlistenAdd: (() => void) | undefined;

    subscribeNativeDrop(
      () => setIsDragging(true),
      () => setIsDragging(false),
      (paths) => {
        void addFilePaths(paths);
      }
    ).then((fn) => {
      unlistenDrop = fn;
    });

    subscribeEvent<string[]>("studio-add-files", (paths) => {
      void addFilePaths(paths);
    }).then((fn) => {
      unlistenAdd = fn;
    });

    return () => {
      unlistenDrop?.();
      unlistenAdd?.();
    };
  }, []);

  const handlePickFiles = async () => {
    const picked = await pickFilesDialog();
    await addFilePaths(picked);
  };

  const handlePickOutputDir = async () => {
    const dir = await pickOutputFolderDialog();
    if (dir) {
      saveLastOutputDir(dir);
      setOptions((prev) => ({ ...prev, outputDir: dir }));
    }
  };

  const handleUpdateOptions = (patch: Partial<ConversionOptions>) => {
    if ("outputDir" in patch) {
      saveLastOutputDir(patch.outputDir ?? null);
    }
    setOptions((prev) => ({ ...prev, ...patch }));
  };

  const handleApplyPreset = (preset: ConversionPreset) => {
    setOptions((prev) => ({ ...prev, ...preset.options }));
    handleSelectTarget(preset.targetFormat);
  };

  const handlePreviewFile = async (path: string) => {
    try {
      const preview = await readFilePreview(path);
      setActivePreview(preview);
    } catch {
      // Fallback: reveal file in OS file manager
      void revealInFolder(path);
    }
  };

  const handleConvert = async () => {
    if (files.length === 0 || !selectedTarget || isConverting) return;
    // Persist user's target choice for single-extension batches
    const uniqueExts = new Set(files.map((f) => f.extension));
    if (uniqueExts.size === 1) {
      rememberTargetForExtension(files[0].extension, selectedTarget);
    }

    setIsConverting(true);
    setLastSummary(null);
    try {
      const summary = await convertFiles({
        files: files.map((f) => f.path),
        targetFormat: selectedTarget,
        options,
      });
      setLastSummary(summary);
      if (summary.succeeded > 0) {
        setRecentHistory(recordSummaryInHistory(summary));
        if (recordConversionAndShouldPrompt()) {
          setTimeout(() => setShowSupportPopup(true), 550);
        }
      }
    } catch (err) {
      setLastSummary({
        total: files.length,
        succeeded: 0,
        failed: files.length,
        cancelled: false,
        totalInputBytes: 0,
        totalOutputBytes: 0,
        totalDurationMs: 0,
        results: [
          {
            sourcePath: "Batch",
            outputPaths: [],
            targetFormat: selectedTarget,
            engineUsed: "Error",
            success: false,
            error: String(err),
            warnings: [],
            inputBytes: 0,
            outputBytes: 0,
            durationMs: 0,
          },
        ],
      });
    } finally {
      setIsConverting(false);
    }
  };

  const tier2DetectedCount = engines.filter((e) => e.tier === 2 && e.available).length;

  const pageTitle = {
    studio: "Convert",
    engines: "Local Engines",
    "os-menu": isApple ? "Finder, Tray & Agents" : "Context Menus & Agents",
    settings: "Settings",
  }[tab];

  return (
    <div className="os-window flex h-screen overflow-hidden">
      {/* Native Left Sidebar: Fluent 2 NavigationView (Windows) / Source List (macOS) */}
      <aside
        className={`os-sidebar flex shrink-0 flex-col justify-between ${
          isApple ? "os-divider-r w-[212px] px-2.5 py-3" : "w-[224px] px-2.5 py-3"
        }`}
      >
        <div className="space-y-4">
          <div className="flex items-center gap-2.5 px-2.5 py-1">
            <BrandMark size={24} />
            <div className="min-w-0">
              <div className="truncate text-[13.5px] font-semibold leading-tight">Reforma</div>
              <div className="os-text-tertiary truncate text-[11px]">SoftwareBrotherHood</div>
            </div>
          </div>

          <div className="space-y-1">
            {isApple && (
              <div className="os-text-tertiary px-2.5 pt-1 pb-0.5 text-[10.5px] font-semibold tracking-wider uppercase">
                Workspace
              </div>
            )}

            <button
              type="button"
              className="nav-item"
              data-active={tab === "studio"}
              onClick={() => setTab("studio")}
            >
              <ArrowLeftRight className="h-4 w-4 shrink-0 opacity-85" />
              <span className="flex-1">Convert</span>
              {files.length > 0 && (
                <span className="mono os-text-tertiary text-[11px]">{files.length}</span>
              )}
            </button>

            {isApple && (
              <div className="os-text-tertiary px-2.5 pt-3 pb-0.5 text-[10.5px] font-semibold tracking-wider uppercase">
                System
              </div>
            )}

            <button
              type="button"
              className="nav-item"
              data-active={tab === "engines"}
              onClick={() => setTab("engines")}
            >
              <Cpu className="h-4 w-4 shrink-0 opacity-85" />
              <span className="flex-1">Local Engines</span>
              <span className="mono os-text-tertiary text-[11px]">3+{tier2DetectedCount}</span>
            </button>

            <button
              type="button"
              className="nav-item"
              data-active={tab === "os-menu"}
              onClick={() => setTab("os-menu")}
            >
              <MousePointerClick className="h-4 w-4 shrink-0 opacity-85" />
              <span className="flex-1">{isApple ? "Finder & Agents" : "Menus & Agents"}</span>
              {osMenu?.installed && (
                <span
                  className="h-2 w-2 rounded-full"
                  style={{ backgroundColor: "var(--success-fg)" }}
                />
              )}
            </button>
          </div>
        </div>

        <div className="space-y-2 pt-2">
          {/* Native Support Card: Larger Donate CTA + Smaller 5-Star GitHub button */}
          <div className="os-card space-y-1.5 p-2.5">
            <button
              type="button"
              onClick={() => openExternalUrl(DONATE_URL)}
              className="os-btn os-btn-primary w-full !min-h-[36px] !text-[13px] !font-semibold"
              title="Support SoftwareBrotherHood on Ko-fi"
            >
              <Coffee className="h-4 w-4 shrink-0" />
              Donate on Ko-fi
            </button>
            <button
              type="button"
              onClick={() => openExternalUrl(GITHUB_REPO_URL)}
              className="os-btn w-full !min-h-[24px] !py-0.5 !text-[11px]"
              title="Give Reforma 5 stars on GitHub"
            >
              <span className="inline-flex items-center gap-[1px]" style={{ color: "var(--warning-fg)" }}>
                <Star className="h-2.5 w-2.5 fill-current" />
                <Star className="h-2.5 w-2.5 fill-current" />
                <Star className="h-2.5 w-2.5 fill-current" />
                <Star className="h-2.5 w-2.5 fill-current" />
                <Star className="h-2.5 w-2.5 fill-current" />
              </span>
              <span>5 Stars on GitHub</span>
            </button>
          </div>

          <button
            type="button"
            className="nav-item"
            data-active={tab === "settings"}
            onClick={() => setTab("settings")}
          >
            <Settings className="h-4 w-4 shrink-0 opacity-85" />
            <span className="flex-1">Settings</span>
          </button>

          <div className="os-divider-t mt-2 flex items-center justify-between px-2.5 pt-2.5">
            <span className="os-text-tertiary text-[11px]">
              {portable?.isPortable ? "Portable" : "Offline"} · v{platform.version}
            </span>
            <button
              type="button"
              onClick={() => onChangeTheme(isDark ? "light" : "dark")}
              className="os-btn os-btn-subtle !min-h-[24px] !px-1.5"
              title={isDark ? "Switch to Light Mode" : "Switch to Dark Mode"}
              aria-label="Toggle light and dark theme"
            >
              {isDark ? (
                <Sun className="os-text-secondary h-3.5 w-3.5" />
              ) : (
                <Moon className="os-text-secondary h-3.5 w-3.5" />
              )}
            </button>
          </div>
        </div>
      </aside>

      {/* Main Content Region */}
      <div
        className={`os-content flex flex-1 flex-col overflow-hidden ${
          isFluent ? "mt-1.5 rounded-tl-[8px]" : ""
        }`}
        style={
          isFluent
            ? {
                borderTop: "1px solid var(--border-card)",
                borderLeft: "1px solid var(--border-card)",
              }
            : undefined
        }
      >
        {!isFluent && (
          <header
            className="os-divider-b flex h-[48px] shrink-0 items-center justify-between px-5"
            style={{ backgroundColor: "var(--bg-content)" }}
          >
            <span className="text-[14.5px] font-semibold tracking-tight">{pageTitle}</span>

            <div className="flex items-center gap-2">
              {tab === "studio" && (
                <button
                  type="button"
                  onClick={() => setShowInspector((v) => !v)}
                  className="os-btn"
                  style={
                    showInspector
                      ? {
                          backgroundColor: "var(--accent-subtle)",
                          borderColor: "var(--accent-border)",
                          color: "var(--accent)",
                        }
                      : undefined
                  }
                  title="Toggle Inspector"
                >
                  <PanelRight className="h-3.5 w-3.5" />
                  Inspector
                </button>
              )}
            </div>
          </header>
        )}

        <main className="flex flex-1 overflow-hidden">
          {tab === "studio" && (
            <>
              <MorphPortal
                osStyle={resolvedStyle}
                files={files}
                targets={targets}
                selectedTarget={selectedTarget}
                onSelectTarget={handleSelectTarget}
                onPickFiles={handlePickFiles}
                onRemoveFile={(path) => {
                  setFiles((prev) => prev.filter((f) => f.path !== path));
                  setLastSummary(null);
                }}
                onMoveFile={(fromIdx, toIdx) => {
                  setFiles((prev) => reorderList(prev, fromIdx, toIdx));
                }}
                onClearAll={() => {
                  setFiles([]);
                  setLastSummary(null);
                }}
                onConvert={handleConvert}
                onCancelConvert={() => {
                  void cancelConversion();
                }}
                onRevealFile={(path) => {
                  void revealInFolder(path);
                }}
                onPreviewFile={(path) => {
                  void handlePreviewFile(path);
                }}
                onOpenEngineHub={() => setTab("engines")}
                recentHistory={recentHistory}
                onClearHistory={() => {
                  clearRecentHistory();
                  setRecentHistory([]);
                }}
                isDragging={isDragging}
                isConverting={isConverting}
                options={options}
                onUpdateOptions={handleUpdateOptions}
                lastSummary={lastSummary}
              />
              {(isFluent || showInspector) && (
                <OptionsDrawer
                  osStyle={resolvedStyle}
                  files={files}
                  selectedTarget={selectedTarget}
                  options={options}
                  onUpdateOptions={handleUpdateOptions}
                  onApplyPreset={handleApplyPreset}
                  onPickOutputDir={handlePickOutputDir}
                />
              )}
            </>
          )}

          {tab === "engines" && (
            <EngineHub
              osStyle={resolvedStyle}
              engines={engines}
              platformOs={platform.os}
              onRescan={async () => {
                const updated = await rescanEngines();
                setEngines(updated);
              }}
            />
          )}

          {tab === "os-menu" && (
            <OsMenuSettings
              osStyle={resolvedStyle}
              status={osMenu}
              platform={platform}
              agentSkills={agentSkills}
              onInstall={async () => {
                const updated = await installOsMenu();
                setOsMenu(updated);
              }}
              onUninstall={async () => {
                const updated = await uninstallOsMenu();
                setOsMenu(updated);
              }}
              onInstallAgentSkill={async (id) => {
                const updated = await installAgentSkill(id);
                setAgentSkills(updated);
              }}
              onUninstallAgentSkill={async (id) => {
                const updated = await uninstallAgentSkill(id);
                setAgentSkills(updated);
              }}
            />
          )}

          {tab === "settings" && (
            <AppearanceSettings
              stylePref={stylePref}
              resolvedStyle={resolvedStyle}
              onChangeStyle={onChangeStyle}
              themeMode={themeMode}
              onChangeTheme={onChangeTheme}
              platform={platform}
              portable={portable}
            />
          )}
        </main>
      </div>

      {/* In-App Result Preview Modal */}
      <ResultPreviewModal
        osStyle={resolvedStyle}
        preview={activePreview}
        onClose={() => setActivePreview(null)}
        onReveal={(path) => {
          void revealInFolder(path);
        }}
      />

      {/* Polite Support & Donation Modal */}
      <SupportPromptModal
        open={showSupportPopup}
        onRemindLater={() => {
          snoozeSupportPrompt();
          setShowSupportPopup(false);
        }}
        onDismissForever={() => {
          dismissSupportPromptForever();
          setShowSupportPopup(false);
        }}
      />
    </div>
  );
};

export default App;
