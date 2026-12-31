import React from "react";
import { Coffee, HardDrive, Info, Laptop, Palette, ShieldCheck, Star } from "lucide-react";
import type { PlatformInfo, PortableStatus } from "../types";
import { DONATE_URL, GITHUB_REPO_URL } from "../lib/preferences";
import { openExternalUrl } from "../lib/tauriApi";
import { BrandMark, NativeSegmented, type OsStyle, type ThemeMode } from "./NativeControls";

export type StylePreference = "auto" | OsStyle;

interface AppearanceSettingsProps {
  stylePref: StylePreference;
  resolvedStyle: OsStyle;
  onChangeStyle: (pref: StylePreference) => void;
  themeMode: ThemeMode;
  onChangeTheme: (mode: ThemeMode) => void;
  platform: PlatformInfo;
  portable: PortableStatus | null;
}

export const AppearanceSettings: React.FC<AppearanceSettingsProps> = ({
  stylePref,
  resolvedStyle,
  onChangeStyle,
  themeMode,
  onChangeTheme,
  platform,
  portable,
}) => {
  const isApple = resolvedStyle === "apple";

  return (
    <div className="flex-1 overflow-y-auto px-7 py-6">
      <div className="mx-auto max-w-3xl space-y-6">
        {!isApple && (
          <div>
            <h1 className="text-[22px] font-semibold tracking-tight">Settings</h1>
            <p className="os-text-secondary mt-1 text-[13px]">
              Customize appearance, native platform style, portable mode, and privacy details.
            </p>
          </div>
        )}

        {/* Appearance Section */}
        <section className="space-y-2">
          <div className="os-text-secondary px-1 text-[11.5px] font-semibold tracking-wide uppercase">
            Appearance
          </div>
          <div className="os-card divide-y divide-[var(--border-divider)] overflow-hidden">
            <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-3.5">
              <div className="flex items-center gap-3">
                <Palette className="os-text-secondary h-4 w-4 shrink-0" />
                <div>
                  <div className="text-[13px] font-medium">App theme</div>
                  <div className="os-text-secondary text-[12px]">
                    Syncs with your OS titlebar and system appearance
                  </div>
                </div>
              </div>
              <NativeSegmented
                value={themeMode}
                onChange={onChangeTheme}
                options={[
                  { value: "system", label: "System" },
                  { value: "light", label: "Light" },
                  { value: "dark", label: "Dark" },
                ]}
              />
            </div>

            <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-3.5">
              <div className="flex items-center gap-3">
                <Laptop className="os-text-secondary h-4 w-4 shrink-0" />
                <div>
                  <div className="text-[13px] font-medium">Native interface style</div>
                  <div className="os-text-secondary text-[12px]">
                    Auto selects Fluent 2 on Windows, Apple HIG on macOS, and Adwaita on Linux
                  </div>
                </div>
              </div>
              <NativeSegmented
                value={stylePref}
                onChange={onChangeStyle}
                options={[
                  { value: "auto", label: "Auto" },
                  { value: "fluent", label: "Fluent 2" },
                  { value: "apple", label: "Apple HIG" },
                  { value: "adwaita", label: "Adwaita" },
                ]}
              />
            </div>
          </div>
        </section>

        {/* Storage & Portable Mode */}
        <section className="space-y-2">
          <div className="os-text-secondary px-1 text-[11.5px] font-semibold tracking-wide uppercase">
            Storage & Portable Mode
          </div>
          <div className="os-card divide-y divide-[var(--border-divider)] overflow-hidden">
            <div className="flex items-start justify-between gap-3 px-4 py-3.5">
              <div className="flex items-start gap-3">
                <HardDrive className="os-text-secondary mt-0.5 h-4 w-4 shrink-0" />
                <div>
                  <div className="flex items-center gap-2 text-[13px] font-medium">
                    <span>Portable mode</span>
                    <span
                      className="px-1.5 py-0.5 text-[10.5px] font-medium"
                      style={{
                        backgroundColor: portable?.isPortable
                          ? "var(--success-bg)"
                          : "var(--bg-subtle)",
                        color: portable?.isPortable
                          ? "var(--success-fg)"
                          : "var(--text-secondary)",
                        borderRadius: "var(--radius-badge)",
                      }}
                    >
                      {portable?.isPortable ? "Active" : "Standard install"}
                    </span>
                  </div>
                  <div className="os-text-secondary mt-0.5 text-[12px]">
                    Place an empty <code className="mono">reforma.portable</code> file next to the
                    executable to keep all settings beside the app without touching user profiles.
                  </div>
                  {portable?.dataDir && (
                    <div className="os-text-tertiary mono mt-1 text-[11px]">
                      Data dir: {portable.dataDir}
                    </div>
                  )}
                </div>
              </div>
            </div>
          </div>
        </section>

        {/* Privacy & Architecture */}
        <section className="space-y-2">
          <div className="os-text-secondary px-1 text-[11.5px] font-semibold tracking-wide uppercase">
            Privacy & Security
          </div>
          <div className="os-card divide-y divide-[var(--border-divider)] overflow-hidden">
            <div className="flex items-start gap-3 px-4 py-3.5">
              <ShieldCheck
                className="mt-0.5 h-4 w-4 shrink-0"
                style={{ color: "var(--success-fg)" }}
              />
              <div>
                <div className="text-[13px] font-medium">100% Local Offline Execution</div>
                <div className="os-text-secondary mt-0.5 text-[12px] leading-relaxed">
                  Every image, PDF, document, e-book, subtitle, archive, and spreadsheet conversion
                  runs natively in Rust on your CPU. Reforma makes zero network requests, uploads
                  nothing, and collects zero telemetry.
                </div>
              </div>
            </div>
          </div>
        </section>

        {/* About & Support */}
        <section className="space-y-2">
          <div className="os-text-secondary px-1 text-[11.5px] font-semibold tracking-wide uppercase">
            About & Support
          </div>
          <div className="os-card divide-y divide-[var(--border-divider)] overflow-hidden">
            <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-4">
              <div className="flex items-center gap-3.5">
                <BrandMark size={34} />
                <div>
                  <div className="text-[14px] font-semibold">Reforma</div>
                  <div className="os-text-secondary text-[12px]">
                    Version {platform.version} · {platform.os} ({platform.arch}) · MIT Open Source
                  </div>
                </div>
              </div>
              <div className="os-text-secondary flex items-center gap-1.5 text-[12px]">
                <Info className="h-3.5 w-3.5" />
                SoftwareBrotherHood
              </div>
            </div>

            <div className="flex flex-wrap items-center justify-between gap-3 px-4 py-3.5">
              <div className="os-text-secondary max-w-md text-[12.5px]">
                Reforma is free forever with no ads. Support open-source development or star the
                project on GitHub.
              </div>
              <div className="flex flex-wrap items-center gap-2">
                <button
                  type="button"
                  onClick={() => openExternalUrl(DONATE_URL)}
                  className="os-btn os-btn-primary !min-h-[36px] !px-4 !text-[13.5px]"
                >
                  <Coffee className="h-4 w-4" />
                  Donate on Ko-fi
                </button>
                <button
                  type="button"
                  onClick={() => openExternalUrl(GITHUB_REPO_URL)}
                  className="os-btn !min-h-[26px] !px-2.5 !text-[11.5px]"
                >
                  <span className="inline-flex items-center gap-[1px]" style={{ color: "var(--warning-fg)" }}>
                    <Star className="h-2.5 w-2.5 fill-current" />
                    <Star className="h-2.5 w-2.5 fill-current" />
                    <Star className="h-2.5 w-2.5 fill-current" />
                    <Star className="h-2.5 w-2.5 fill-current" />
                    <Star className="h-2.5 w-2.5 fill-current" />
                  </span>
                  5 Stars on GitHub
                </button>
              </div>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
};
