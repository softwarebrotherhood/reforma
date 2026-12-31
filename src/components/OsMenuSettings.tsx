import React, { useState } from "react";
import {
  Bot,
  CheckCircle2,
  ChevronRight,
  Command,
  MousePointerClick,
  RefreshCw,
  Trash2,
} from "lucide-react";
import type { AgentSkillTarget, OsMenuStatus, PlatformInfo } from "../types";
import { NativeInfoBar, type OsStyle } from "./NativeControls";

interface OsMenuSettingsProps {
  osStyle: OsStyle;
  status: OsMenuStatus | null;
  platform: PlatformInfo;
  agentSkills: AgentSkillTarget[];
  onInstall: () => Promise<void>;
  onUninstall: () => Promise<void>;
  onInstallAgentSkill: (targetId: string) => Promise<void>;
  onUninstallAgentSkill: (targetId: string) => Promise<void>;
}

export const OsMenuSettings: React.FC<OsMenuSettingsProps> = ({
  osStyle,
  status,
  platform,
  agentSkills,
  onInstall,
  onUninstall,
  onInstallAgentSkill,
  onUninstallAgentSkill,
}) => {
  const [busy, setBusy] = useState(false);
  const [agentBusyId, setAgentBusyId] = useState<string | null>(null);
  const [feedback, setFeedback] = useState<{ tone: "success" | "danger"; text: string } | null>(
    null
  );
  const isApple = osStyle === "apple";

  const handleAction = async (install: boolean) => {
    setBusy(true);
    setFeedback(null);
    try {
      if (install) {
        await onInstall();
        setFeedback({
          tone: "success",
          text: "Context menu integration registered cleanly in user-space (no administrator prompt required).",
        });
      } else {
        await onUninstall();
        setFeedback({
          tone: "success",
          text: "All Reforma context menu entries were removed cleanly.",
        });
      }
    } catch (err) {
      setFeedback({ tone: "danger", text: String(err) });
    } finally {
      setBusy(false);
    }
  };

  const handleAgentSkill = async (targetId: string, install: boolean) => {
    setAgentBusyId(targetId);
    setFeedback(null);
    try {
      if (install) {
        await onInstallAgentSkill(targetId);
        setFeedback({
          tone: "success",
          text: "Reforma AI Agent skill installed! Your coding agent can now invoke Reforma's offline CLI.",
        });
      } else {
        await onUninstallAgentSkill(targetId);
        setFeedback({
          tone: "success",
          text: "Removed Reforma skill from the selected AI agent directory.",
        });
      }
    } catch (err) {
      setFeedback({ tone: "danger", text: String(err) });
    } finally {
      setAgentBusyId(null);
    }
  };

  return (
    <div className="flex-1 overflow-y-auto px-7 py-6">
      <div className="mx-auto max-w-3xl space-y-6">
        {!isApple && (
          <div>
            <h1 className="text-[22px] font-semibold tracking-tight">
              Context menus, tray & AI agents
            </h1>
            <p className="os-text-secondary mt-0.5 text-[13px]">
              Convert files directly from File Explorer, Finder, Linux file managers, or local AI
              coding agents.
            </p>
          </div>
        )}

        {feedback && (
          <NativeInfoBar
            tone={feedback.tone}
            title={feedback.tone === "success" ? "Integration updated" : "Operation failed"}
            subtitle={feedback.text}
          />
        )}

        {/* Primary Right-Click Integration Card */}
        <section className="space-y-2">
          <div className="os-text-secondary px-1 text-[11.5px] font-semibold tracking-wide uppercase">
            File manager integration
          </div>
          <div className="os-card divide-y divide-[var(--border-divider)] overflow-hidden">
            <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-4">
              <div className="flex items-start gap-3">
                <MousePointerClick className="os-text-secondary mt-0.5 h-4 w-4 shrink-0" />
                <div>
                  <div className="flex items-center gap-2">
                    <span className="text-[13.5px] font-semibold">Right-click context menu</span>
                    {status?.installed ? (
                      <span
                        className="inline-flex items-center gap-1 px-2 py-0.5 text-[11px] font-medium"
                        style={{
                          backgroundColor: "var(--success-bg)",
                          color: "var(--success-fg)",
                          border: "1px solid var(--success-border)",
                          borderRadius: "var(--radius-badge)",
                        }}
                      >
                        <CheckCircle2 className="h-3 w-3" />
                        Installed
                      </span>
                    ) : (
                      <span
                        className="os-text-secondary px-2 py-0.5 text-[11px]"
                        style={{
                          backgroundColor: "var(--bg-subtle)",
                          border: "1px solid var(--border-card)",
                          borderRadius: "var(--radius-badge)",
                        }}
                      >
                        Not installed
                      </span>
                    )}
                  </div>
                  <p className="os-text-secondary mt-1 max-w-lg text-[12px] leading-relaxed">
                    {status?.details ??
                      "Adds a smart Reforma submenu to supported images, PDFs, documents, e-books, subtitles, archives, and spreadsheets."}
                  </p>
                </div>
              </div>

              <div className="flex items-center gap-2">
                {status?.installed ? (
                  <>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => handleAction(true)}
                      className="os-btn"
                    >
                      <RefreshCw className="h-3.5 w-3.5" />
                      Refresh
                    </button>
                    <button
                      type="button"
                      disabled={busy}
                      onClick={() => handleAction(false)}
                      className="os-btn os-btn-danger"
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                      Uninstall
                    </button>
                  </>
                ) : (
                  <button
                    type="button"
                    disabled={busy}
                    onClick={() => handleAction(true)}
                    className="os-btn os-btn-primary"
                  >
                    {busy ? "Installing…" : "Install context menu"}
                  </button>
                )}
              </div>
            </div>

            {/* Global Shortcut & System Tray Row */}
            <div className="flex flex-wrap items-center justify-between gap-4 px-4 py-3.5">
              <div className="flex items-center gap-3">
                <Command className="os-text-secondary h-4 w-4 shrink-0" />
                <div>
                  <div className="text-[13px] font-medium">
                    {isApple ? "Menu bar & Quick Reforma shortcut" : "System tray & Quick Reforma shortcut"}
                  </div>
                  <div className="os-text-secondary text-[12px]">
                    Press anytime to open Quick Reforma (press Tab inside to flip Convert / Tools)
                  </div>
                </div>
              </div>
              <kbd
                className="mono px-2.5 py-1 text-[12px] font-semibold"
                style={{
                  backgroundColor: "var(--bg-subtle)",
                  border: "1px solid var(--border-control)",
                  borderRadius: "var(--radius-control)",
                }}
              >
                {platform.shortcut}
              </kbd>
            </div>
          </div>
        </section>

        {/* Connect to Local AI Agents (1-Click Skill Installer) */}
        <section className="space-y-2">
          <div className="os-text-secondary px-1 text-[11.5px] font-semibold tracking-wide uppercase">
            Connect to local AI agents (CLI Skill)
          </div>
          <div className="os-card divide-y divide-[var(--border-divider)] overflow-hidden">
            {agentSkills.length === 0 ? (
              <div className="os-text-secondary flex items-start gap-3 px-4 py-4 text-[12.5px]">
                <Bot className="mt-0.5 h-4 w-4 shrink-0" />
                <div>
                  No existing AI agent skill directories detected (`~/.gemini/antigravity`,
                  `~/.claude`, `~/.codex`, `~/.cursor`, `~/.agents`). You can still call Reforma
                  directly from any terminal via{" "}
                  <code className="mono">reforma capabilities --json</code>.
                </div>
              </div>
            ) : (
              agentSkills.map((agent) => (
                <div
                  key={agent.id}
                  className="flex flex-wrap items-center justify-between gap-3 px-4 py-3.5"
                >
                  <div className="flex min-w-0 items-start gap-3">
                    <Bot className="os-text-secondary mt-0.5 h-4 w-4 shrink-0" />
                    <div className="min-w-0">
                      <div className="flex items-center gap-2">
                        <span className="text-[13px] font-semibold">{agent.name}</span>
                        {agent.installed && (
                          <span
                            className="inline-flex items-center gap-1 px-1.5 py-0.5 text-[10.5px] font-medium"
                            style={{
                              backgroundColor: "var(--success-bg)",
                              color: "var(--success-fg)",
                              border: "1px solid var(--success-border)",
                              borderRadius: "var(--radius-badge)",
                            }}
                          >
                            Connected
                          </span>
                        )}
                      </div>
                      <div className="os-text-tertiary mono truncate text-[11px]">
                        {agent.skillPath}
                      </div>
                    </div>
                  </div>

                  <div className="flex shrink-0 items-center gap-1.5">
                    {agent.installed ? (
                      <>
                        <button
                          type="button"
                          disabled={agentBusyId === agent.id}
                          onClick={() => handleAgentSkill(agent.id, true)}
                          className="os-btn"
                        >
                          Update
                        </button>
                        <button
                          type="button"
                          disabled={agentBusyId === agent.id}
                          onClick={() => handleAgentSkill(agent.id, false)}
                          className="os-btn os-btn-danger"
                        >
                          Remove
                        </button>
                      </>
                    ) : (
                      <button
                        type="button"
                        disabled={agentBusyId === agent.id}
                        onClick={() => handleAgentSkill(agent.id, true)}
                        className="os-btn os-btn-primary"
                      >
                        {agentBusyId === agent.id ? "Installing…" : "Install skill"}
                      </button>
                    )}
                  </div>
                </div>
              ))
            )}
          </div>
        </section>

        {/* Native Context Menu Preview */}
        <section className="space-y-2">
          <div className="os-text-secondary px-1 text-[11.5px] font-semibold tracking-wide uppercase">
            {isApple ? "Finder Quick Actions preview" : "Windows Explorer submenu preview"}
          </div>
          <div className="os-card grid grid-cols-1 gap-4 p-4 md:grid-cols-2">
            <div
              className="p-1.5 text-[12.5px]"
              style={{
                backgroundColor: "var(--bg-content)",
                border: "1px solid var(--border-card)",
                borderRadius: "var(--radius-card)",
                boxShadow: "var(--shadow-flyout)",
              }}
            >
              <div className="os-text-tertiary px-2.5 py-1 text-[11px]">
                {isApple ? "Quick Actions" : "File Explorer"}
              </div>
              <div
                className="flex items-center justify-between px-2.5 py-1.5 font-medium"
                style={{
                  backgroundColor: "var(--accent)",
                  color: "var(--accent-fg)",
                  borderRadius: "var(--radius-control)",
                }}
              >
                <span>{isApple ? "Convert with Reforma…" : "Reforma"}</span>
                <ChevronRight className="h-3.5 w-3.5" />
              </div>
              <div className="os-text-secondary mt-1 space-y-0.5 pl-3">
                <div className="rounded px-2.5 py-1">Quick Reforma…</div>
                <div className="rounded px-2.5 py-1">Convert to WebP</div>
                <div className="rounded px-2.5 py-1">Convert to PDF / EPUB</div>
                <div className="rounded px-2.5 py-1">Convert to PNG / JPG / SRT</div>
                <div className="os-text-tertiary rounded px-2.5 py-1">Open in Reforma</div>
              </div>
            </div>

            <div className="flex flex-col justify-between space-y-3 text-[12px]">
              <div>
                <div className="font-semibold">Windows 10 & 11</div>
                <p className="os-text-secondary mt-0.5">
                  Per-extension cascading menus under{" "}
                  <code className="mono">HKCU\Software\Classes\SystemFileAssociations</code> with
                  180ms multi-file selection batching.
                </p>
              </div>
              <div>
                <div className="font-semibold">macOS Finder</div>
                <p className="os-text-secondary mt-0.5">
                  Installs Quick Action <code className="mono">.workflow</code> bundles inside{" "}
                  <code className="mono">~/Library/Services</code>.
                </p>
              </div>
              <div>
                <div className="font-semibold">Linux Desktops</div>
                <p className="os-text-secondary mt-0.5">
                  Supports KDE Dolphin, GNOME Nautilus, Cinnamon Nemo, and XFCE Thunar in user-space
                  (no root required).
                </p>
              </div>
            </div>
          </div>
        </section>
      </div>
    </div>
  );
};
