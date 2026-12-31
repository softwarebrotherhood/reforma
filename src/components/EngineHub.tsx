import React, { useState } from "react";
import {
  Check,
  CheckCircle2,
  Copy,
  ExternalLink,
  RefreshCw,
} from "lucide-react";
import type { EngineStatus } from "../types";
import { openExternalUrl } from "../lib/tauriApi";
import type { OsStyle } from "./NativeControls";

interface EngineHubProps {
  osStyle: OsStyle;
  engines: EngineStatus[];
  platformOs: string;
  onRescan: () => Promise<void>;
}

export const EngineHub: React.FC<EngineHubProps> = ({
  osStyle,
  engines,
  platformOs,
  onRescan,
}) => {
  const [scanning, setScanning] = useState(false);
  const [copiedId, setCopiedId] = useState<string | null>(null);
  const isApple = osStyle === "apple";

  const handleRescan = async () => {
    setScanning(true);
    try {
      await onRescan();
    } finally {
      setScanning(false);
    }
  };

  const copyCommand = async (id: string, cmd: string) => {
    try {
      await navigator.clipboard.writeText(cmd);
      setCopiedId(id);
      setTimeout(() => setCopiedId(null), 1600);
    } catch {
      // Ignore clipboard failures
    }
  };

  const tier1 = engines.filter((e) => e.tier === 1);
  const tier2 = engines.filter((e) => e.tier === 2);

  return (
    <div className="flex-1 overflow-y-auto px-7 py-6">
      <div className="mx-auto max-w-3xl space-y-6">
        <div className="flex flex-wrap items-start justify-between gap-4">
          {!isApple ? (
            <div>
              <h1 className="text-[22px] font-semibold tracking-tight">Local engines</h1>
              <p className="os-text-secondary mt-0.5 text-[13px]">
                Built-in native Rust engines work out of the box. Optional engines unlock full
                Office & publishing pipelines locally.
              </p>
            </div>
          ) : (
            <p className="os-text-secondary max-w-xl text-[12.5px]">
              Built-in Rust engines run offline out of the box. Optional local engines expand
              support for Office and publishing formats without bloating the installer.
            </p>
          )}
          <button
            type="button"
            onClick={handleRescan}
            disabled={scanning}
            className="os-btn shrink-0"
          >
            <RefreshCw className={`h-3.5 w-3.5 ${scanning ? "animate-spin" : ""}`} />
            {scanning ? "Scanning…" : "Rescan PATH"}
          </button>
        </div>

        {/* Tier 1 Built-in Engines */}
        <section className="space-y-2">
          <div className="os-text-secondary px-1 text-[11.5px] font-semibold tracking-wide uppercase">
            Built-in engines (Tier 1)
          </div>
          <div className="os-card divide-y divide-[var(--border-divider)] overflow-hidden">
            {tier1.map((eng) => (
              <div key={eng.id} className="px-4 py-3.5">
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="text-[13.5px] font-semibold">{eng.name}</div>
                  <span
                    className="inline-flex items-center gap-1.5 px-2 py-0.5 text-[11.5px] font-medium"
                    style={{
                      backgroundColor: "var(--success-bg)",
                      color: "var(--success-fg)",
                      border: "1px solid var(--success-border)",
                      borderRadius: "var(--radius-badge)",
                    }}
                  >
                    <CheckCircle2 className="h-3 w-3" />
                    Built-in
                  </span>
                </div>
                <p className="os-text-secondary mt-1 text-[12.5px]">{eng.description}</p>
                <div className="mt-2.5 flex flex-wrap gap-1.5">
                  {eng.unlockedFormats.map((fmt) => (
                    <span
                      key={fmt}
                      className="mono os-text-secondary px-1.5 py-0.5 text-[11px]"
                      style={{
                        backgroundColor: "var(--bg-subtle)",
                        border: "1px solid var(--border-card)",
                        borderRadius: "var(--radius-badge)",
                      }}
                    >
                      {fmt}
                    </span>
                  ))}
                </div>
              </div>
            ))}
          </div>
        </section>

        {/* Tier 2 Optional Local Engines */}
        <section className="space-y-2">
          <div className="os-text-secondary px-1 text-[11.5px] font-semibold tracking-wide uppercase">
            Optional external engines (Tier 2)
          </div>
          <div className="os-card divide-y divide-[var(--border-divider)] overflow-hidden">
            {tier2.map((eng) => {
              const osKey =
                platformOs === "macos"
                  ? "macos"
                  : platformOs === "linux"
                    ? "linux"
                    : "windows";
              const hintCmd = eng.installHints[osKey] ?? eng.installHints.windows ?? "";
              return (
                <div key={eng.id} className="px-4 py-4">
                  <div className="flex flex-wrap items-start justify-between gap-3">
                    <div>
                      <div className="flex flex-wrap items-center gap-2">
                        <span className="text-[13.5px] font-semibold">{eng.name}</span>
                        {eng.available ? (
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
                            Detected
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
                      <p className="os-text-secondary mt-1 text-[12.5px]">{eng.description}</p>
                    </div>

                    <button
                      type="button"
                      onClick={() => openExternalUrl(eng.websiteUrl)}
                      className="os-btn shrink-0"
                    >
                      Download
                      <ExternalLink className="h-3 w-3" />
                    </button>
                  </div>

                  {eng.available && (
                    <div
                      className="mono os-text-secondary mt-3 px-3 py-2 text-[11.5px]"
                      style={{
                        backgroundColor: "var(--bg-subtle)",
                        borderRadius: "var(--radius-control)",
                      }}
                    >
                      <div>{eng.version ?? "Detected"}</div>
                      {eng.binaryPath && <div className="mt-0.5 truncate">{eng.binaryPath}</div>}
                    </div>
                  )}

                  {!eng.available && hintCmd && (
                    <div
                      className="mt-3 flex items-center justify-between gap-3 px-3 py-2"
                      style={{
                        backgroundColor: "var(--bg-subtle)",
                        border: "1px solid var(--border-card)",
                        borderRadius: "var(--radius-control)",
                      }}
                    >
                      <code className="mono truncate text-[12px]">{hintCmd}</code>
                      <button
                        type="button"
                        onClick={() => copyCommand(eng.id, hintCmd)}
                        className="os-btn !min-h-[24px] shrink-0 !px-2.5 !text-[11.5px]"
                      >
                        {copiedId === eng.id ? (
                          <>
                            <Check className="h-3 w-3" style={{ color: "var(--success-fg)" }} />
                            Copied
                          </>
                        ) : (
                          <>
                            <Copy className="h-3 w-3" />
                            Copy
                          </>
                        )}
                      </button>
                    </div>
                  )}

                  <div className="mt-2.5 flex flex-wrap gap-1.5">
                    {eng.unlockedFormats.map((fmt) => (
                      <span
                        key={fmt}
                        className="mono os-text-tertiary px-1.5 py-0.5 text-[11px]"
                        style={{
                          backgroundColor: "var(--bg-subtle)",
                          borderRadius: "var(--radius-badge)",
                        }}
                      >
                        {fmt}
                      </span>
                    ))}
                  </div>
                </div>
              );
            })}
          </div>
        </section>
      </div>
    </div>
  );
};
