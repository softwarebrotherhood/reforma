import React, { useEffect, useMemo, useState } from "react";
import {
  CheckCircle2,
  ExternalLink,
  FolderOpen,
  Loader2,
  Upload,
  X,
} from "lucide-react";
import type { BatchConversionSummary, ConversionOptions, FileInspection } from "../types";
import { DEFAULT_OPTIONS } from "../types";
import {
  canOfferMergePdf,
  computeBatchTargets,
  computeSavings,
  formatBytes,
} from "../lib/formatUtils";
import {
  consumePendingFiles,
  convertFiles,
  hideQuickHud,
  inspectFiles,
  openStudioWithFiles,
  pickFilesDialog,
  revealInFolder,
  subscribeEvent,
  subscribeNativeDrop,
} from "../lib/tauriApi";
import { BrandMark, NativeSegmented, NativeToggle, type OsStyle } from "./NativeControls";

interface QuickMorphHudProps {
  osStyle: OsStyle;
}

type HudFace = "convert" | "tools";

interface QuickToolAction {
  id: string;
  label: string;
  hint: string;
  targetFormat: string;
  options: Partial<ConversionOptions>;
}

export const QuickMorphHud: React.FC<QuickMorphHudProps> = ({ osStyle }) => {
  const [files, setFiles] = useState<FileInspection[]>([]);
  const [face, setFace] = useState<HudFace>("convert");
  const [isDragging, setIsDragging] = useState(false);
  const [isConverting, setIsConverting] = useState(false);
  const [mergePdf, setMergePdf] = useState(false);
  const [summary, setSummary] = useState<BatchConversionSummary | null>(null);

  const targets = useMemo(
    () => computeBatchTargets(files).filter((t) => t.available).slice(0, 9),
    [files]
  );

  const quickTools = useMemo<QuickToolAction[]>(() => {
    const hasImages = files.some((f) => f.category === "image" || f.category === "vector");
    const list: QuickToolAction[] = [];
    if (hasImages) {
      list.push({
        id: "web-webp",
        label: "Web WebP",
        hint: "1920px + Strip EXIF",
        targetFormat: "webp",
        options: { maxWidth: 1920, stripMetadata: true },
      });
      list.push({
        id: "shrink-8m",
        label: "Shrink ≤ 8 MB",
        hint: "Discord JPG",
        targetFormat: "jpg",
        options: { targetSizeKb: 8000, stripMetadata: true },
      });
      list.push({
        id: "shrink-250k",
        label: "Shrink ≤ 250 KB",
        hint: "Web JPG",
        targetFormat: "jpg",
        options: { targetSizeKb: 250, stripMetadata: true },
      });
    }
    if (canOfferMergePdf(files)) {
      list.push({
        id: "merge-pdf",
        label: "Combine PDF",
        hint: "Single merged PDF",
        targetFormat: "pdf",
        options: { mergeOutput: true },
      });
    }
    list.push({
      id: "pack-zip",
      label: "Pack ZIP",
      hint: "Bundle into archive",
      targetFormat: "zip",
      options: {},
    });
    return list.slice(0, 9);
  }, [files]);

  const loadPaths = async (paths: string[]) => {
    if (paths.length === 0) return;
    const inspected = await inspectFiles(paths);
    setSummary(null);
    setFiles((prev) => {
      const existing = new Set(prev.map((f) => f.path));
      return [...prev, ...inspected.filter((f) => !existing.has(f.path))];
    });
  };

  useEffect(() => {
    consumePendingFiles("quick-hud").then(loadPaths).catch(() => {});

    let unlistenDrop: (() => void) | undefined;
    let unlistenEvent: (() => void) | undefined;

    subscribeNativeDrop(
      () => setIsDragging(true),
      () => setIsDragging(false),
      (paths) => {
        void loadPaths(paths);
      }
    ).then((fn) => {
      unlistenDrop = fn;
    });

    subscribeEvent<{ files: string[] }>("quick-hud-files", (payload) => {
      if (payload?.files?.length) {
        setFiles([]);
        void loadPaths(payload.files);
      }
    }).then((fn) => {
      unlistenEvent = fn;
    });

    return () => {
      unlistenDrop?.();
      unlistenEvent?.();
    };
  }, []);

  const runQuickConvert = async (
    targetFormat: string,
    extraOptions?: Partial<ConversionOptions>
  ) => {
    if (files.length === 0 || isConverting) return;
    setIsConverting(true);
    setSummary(null);
    try {
      const result = await convertFiles({
        files: files.map((f) => f.path),
        targetFormat,
        options: {
          ...DEFAULT_OPTIONS,
          mergeOutput: mergePdf && targetFormat === "pdf",
          ...extraOptions,
        },
      });
      setSummary(result);
    } finally {
      setIsConverting(false);
    }
  };

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") {
        void hideQuickHud();
      } else if (e.key === "Tab") {
        e.preventDefault();
        setFace((f) => (f === "convert" ? "tools" : "convert"));
      } else if (e.key >= "1" && e.key <= "9") {
        const idx = Number(e.key) - 1;
        if (face === "convert" && targets[idx]) {
          void runQuickConvert(targets[idx].format);
        } else if (face === "tools" && quickTools[idx]) {
          const tool = quickTools[idx];
          void runQuickConvert(tool.targetFormat, tool.options);
        }
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [targets, quickTools, face, files, isConverting, mergePdf]);

  return (
    <div className="os-window flex h-screen flex-col overflow-hidden p-3.5">
      {/* Compact Native Header */}
      <div className="mb-2.5 flex items-center justify-between">
        <div className="flex items-center gap-2">
          <BrandMark size={20} />
          <div>
            <div className="text-[13px] font-semibold leading-tight">Quick Reforma</div>
            <div className="os-text-tertiary text-[11px]">Press 1–9 · Tab flips Convert / Tools</div>
          </div>
        </div>

        <div className="flex items-center gap-1">
          <button
            type="button"
            onClick={() => openStudioWithFiles(files.map((f) => f.path))}
            className="os-btn !min-h-[24px] !px-2 !text-[11.5px]"
          >
            Full window
            <ExternalLink className="h-3 w-3" />
          </button>
          <button
            type="button"
            onClick={() => hideQuickHud()}
            className="os-btn os-btn-subtle !min-h-[24px] !px-1.5"
            aria-label="Close Quick Reforma"
          >
            <X className="h-3.5 w-3.5" />
          </button>
        </div>
      </div>

      {files.length === 0 ? (
        <button
          type="button"
          onClick={async () => {
            const picked = await pickFilesDialog();
            await loadPaths(picked);
          }}
          className="flex flex-1 cursor-pointer flex-col items-center justify-center p-6 text-center transition-colors"
          style={{
            backgroundColor: isDragging ? "var(--accent-subtle)" : "var(--bg-card)",
            border: `1.5px dashed ${isDragging ? "var(--accent)" : "var(--border-control-bottom)"}`,
            borderRadius: "var(--radius-card)",
          }}
        >
          <Upload className="os-text-secondary mb-2 h-6 w-6" />
          <div className="text-[13px] font-semibold">Drop files here</div>
          <div className="os-text-secondary mt-0.5 text-[12px]">Or click to browse disk</div>
        </button>
      ) : (
        <div className="flex flex-1 flex-col justify-between overflow-hidden">
          <div className="space-y-2">
            <div className="os-card p-2.5">
              <div className="flex items-center justify-between text-[12px]">
                <span className="font-semibold">
                  {files.length} {files.length === 1 ? "file" : "files"}
                </span>
                <button
                  type="button"
                  onClick={() => {
                    setFiles([]);
                    setSummary(null);
                  }}
                  className="text-[11.5px] hover:underline"
                  style={{ color: "var(--danger-fg)" }}
                >
                  Clear
                </button>
              </div>
              <div className="mt-1.5 max-h-16 space-y-1 overflow-y-auto">
                {files.map((f) => (
                  <div
                    key={f.path}
                    className="mono os-text-secondary flex items-center justify-between text-[11px]"
                  >
                    <span className="truncate pr-2">{f.name}</span>
                    <span className="os-text-tertiary shrink-0">{formatBytes(f.sizeBytes)}</span>
                  </div>
                ))}
              </div>
            </div>

            <div className="flex items-center justify-between gap-2">
              <NativeSegmented
                fullWidth
                value={face}
                onChange={setFace}
                options={[
                  { value: "convert", label: "Convert (Front)" },
                  { value: "tools", label: "Quick Tools (Tab)" },
                ]}
              />
            </div>

            {face === "convert" && canOfferMergePdf(files) && (
              <div className="os-card flex items-center justify-between px-3 py-1.5 text-[12px]">
                <span>Combine into single PDF</span>
                <NativeToggle
                  osStyle={osStyle}
                  checked={mergePdf}
                  onChange={setMergePdf}
                  label="Combine into single PDF"
                />
              </div>
            )}
          </div>

          <div className="my-2">
            {isConverting ? (
              <div className="os-card flex items-center justify-center gap-2 py-6 text-[12.5px]">
                <Loader2 className="h-4 w-4 animate-spin" style={{ color: "var(--accent)" }} />
                Converting locally…
              </div>
            ) : face === "convert" ? (
              <div className="grid grid-cols-3 gap-1.5">
                {targets.map((t, idx) => (
                  <button
                    key={t.format}
                    type="button"
                    onClick={() => runQuickConvert(t.format)}
                    className="os-btn justify-between !px-2.5"
                  >
                    <span className="mono text-[12px] font-semibold uppercase">{t.format}</span>
                    <kbd
                      className="mono os-text-tertiary px-1 text-[10px]"
                      style={{ backgroundColor: "var(--bg-subtle)", borderRadius: "3px" }}
                    >
                      {idx + 1}
                    </kbd>
                  </button>
                ))}
              </div>
            ) : (
              <div className="grid grid-cols-2 gap-1.5">
                {quickTools.map((tool, idx) => (
                  <button
                    key={tool.id}
                    type="button"
                    onClick={() => runQuickConvert(tool.targetFormat, tool.options)}
                    className="os-btn justify-between !py-2 text-left"
                  >
                    <div className="min-w-0">
                      <div className="truncate text-[12px] font-semibold">{tool.label}</div>
                      <div className="os-text-tertiary truncate text-[10.5px]">{tool.hint}</div>
                    </div>
                    <kbd
                      className="mono os-text-tertiary ml-1 shrink-0 px-1 text-[10px]"
                      style={{ backgroundColor: "var(--bg-subtle)", borderRadius: "3px" }}
                    >
                      {idx + 1}
                    </kbd>
                  </button>
                ))}
              </div>
            )}
          </div>

          {summary && (
            <div
              className="flex items-center justify-between px-3 py-2 text-[12px]"
              style={{
                backgroundColor: "var(--success-bg)",
                border: "1px solid var(--success-border)",
                borderRadius: "var(--radius-card)",
              }}
            >
              <div className="flex items-center gap-2">
                <CheckCircle2 className="h-4 w-4" style={{ color: "var(--success-fg)" }} />
                <span className="font-medium">
                  Done ({summary.totalDurationMs} ms)
                  {(() => {
                    const s = computeSavings(summary.totalInputBytes, summary.totalOutputBytes);
                    return s.smaller && s.percent > 0 ? ` · -${s.percent}%` : "";
                  })()}
                </span>
              </div>
              {summary.results[0]?.outputPaths[0] && (
                <button
                  type="button"
                  onClick={() => revealInFolder(summary.results[0].outputPaths[0])}
                  className="os-btn !min-h-[24px] !px-2 !text-[11px]"
                >
                  <FolderOpen className="h-3 w-3" />
                  Reveal
                </button>
              )}
            </div>
          )}
        </div>
      )}
    </div>
  );
};
