import React from "react";
import {
  Archive,
  ArrowDown,
  ArrowRight,
  ArrowUp,
  BookOpen,
  Captions,
  Clock,
  Eye,
  FileCode2,
  FileImage,
  FileSpreadsheet,
  FileText,
  FolderOpen,
  Layers,
  Loader2,
  Lock,
  Plus,
  Square,
  Trash2,
  Upload,
  X,
} from "lucide-react";
import type {
  BatchConversionSummary,
  ConversionOptions,
  FileCategory,
  FileInspection,
  RecentConversionEntry,
  TargetSuggestion,
} from "../types";
import { canOfferMergePdf, computeSavings, formatBytes } from "../lib/formatUtils";
import { NativeInfoBar, type OsStyle } from "./NativeControls";

interface MorphPortalProps {
  osStyle: OsStyle;
  files: FileInspection[];
  targets: TargetSuggestion[];
  selectedTarget: string | null;
  onSelectTarget: (fmt: string) => void;
  onPickFiles: () => void;
  onRemoveFile: (path: string) => void;
  onMoveFile: (fromIdx: number, toIdx: number) => void;
  onClearAll: () => void;
  onConvert: () => void;
  onCancelConvert: () => void;
  onRevealFile: (path: string) => void;
  onPreviewFile: (path: string) => void;
  onOpenEngineHub: () => void;
  recentHistory: RecentConversionEntry[];
  onClearHistory: () => void;
  isDragging: boolean;
  isConverting: boolean;
  options: ConversionOptions;
  onUpdateOptions: (patch: Partial<ConversionOptions>) => void;
  lastSummary: BatchConversionSummary | null;
}

function CategoryGlyph({ category }: { category: FileCategory }) {
  const cls = "h-4 w-4 shrink-0";
  switch (category) {
    case "image":
    case "vector":
      return <FileImage className={cls} style={{ color: "var(--accent)" }} />;
    case "pdf":
      return <FileText className={cls} style={{ color: "var(--danger-fg)" }} />;
    case "ebook":
      return <BookOpen className={cls} style={{ color: "var(--accent)" }} />;
    case "subtitle":
      return <Captions className={cls} style={{ color: "var(--warning-fg)" }} />;
    case "archive":
      return <Archive className={cls} style={{ color: "var(--text-secondary)" }} />;
    case "data":
      return <FileSpreadsheet className={cls} style={{ color: "var(--success-fg)" }} />;
    case "document":
      return <FileCode2 className={cls} style={{ color: "var(--accent)" }} />;
    default:
      return <FileText className={cls} style={{ color: "var(--text-secondary)" }} />;
  }
}

export const MorphPortal: React.FC<MorphPortalProps> = ({
  osStyle,
  files,
  targets,
  selectedTarget,
  onSelectTarget,
  onPickFiles,
  onRemoveFile,
  onMoveFile,
  onClearAll,
  onConvert,
  onCancelConvert,
  onRevealFile,
  onPreviewFile,
  onOpenEngineHub,
  recentHistory,
  onClearHistory,
  isDragging,
  isConverting,
  options,
  onUpdateOptions,
  lastSummary,
}) => {
  const isApple = osStyle === "apple";
  const showMergeToggle = canOfferMergePdf(files);
  const selectedSuggestion = targets.find((t) => t.format === selectedTarget);
  const canExecute =
    files.length > 0 &&
    selectedTarget !== null &&
    (!selectedSuggestion || selectedSuggestion.available) &&
    !isConverting;

  const totalInputBytes = files.reduce((acc, f) => acc + f.sizeBytes, 0);
  const revealLabel = isApple ? "Reveal in Finder" : "Open Folder";

  if (files.length === 0) {
    return (
      <div className="flex flex-1 flex-col overflow-y-auto">
        {!isApple && (
          <div className="px-7 pt-6 pb-2">
            <h1 className="text-[22px] font-semibold tracking-tight">Convert files</h1>
            <p className="os-text-secondary mt-0.5 text-[13px]">
              Convert images, PDFs, documents, e-books, subtitles, archives, and spreadsheets
              locally.
            </p>
          </div>
        )}

        <div className="flex flex-1 flex-col items-center justify-center gap-6 p-7">
          <div
            onClick={onPickFiles}
            role="button"
            tabIndex={0}
            onKeyDown={(e) => {
              if (e.key === "Enter" || e.key === " ") onPickFiles();
            }}
            className="flex w-full max-w-xl cursor-pointer flex-col items-center justify-center px-8 py-11 text-center transition-colors"
            style={{
              backgroundColor: isDragging ? "var(--accent-subtle)" : "var(--bg-card)",
              border: `1.5px dashed ${isDragging ? "var(--accent)" : "var(--border-control-bottom)"}`,
              borderRadius: "var(--radius-card)",
            }}
          >
            <div
              className="mb-4 flex h-12 w-12 items-center justify-center rounded-full"
              style={{
                backgroundColor: isDragging ? "var(--accent)" : "var(--bg-subtle)",
                color: isDragging ? "var(--accent-fg)" : "var(--text-secondary)",
              }}
            >
              <Upload className="h-5 w-5" />
            </div>

            <h2 className="text-[16px] font-semibold">
              {isDragging ? "Drop files to add to queue" : "Drag and drop files here"}
            </h2>
            <p className="os-text-secondary mt-1 max-w-sm text-[12.5px]">
              Drop a single file or a mixed batch. Reforma remembers your preferred target per file
              type.
            </p>

            <button
              type="button"
              className="os-btn os-btn-primary mt-5"
              onClick={(e) => {
                e.stopPropagation();
                onPickFiles();
              }}
            >
              <Plus className="h-4 w-4" />
              Browse files…
            </button>

            <div className="os-text-tertiary mt-7 flex flex-wrap items-center justify-center gap-x-3 gap-y-1.5 text-[11.5px]">
              <span>Images & SVG</span>
              <span>·</span>
              <span>PDF</span>
              <span>·</span>
              <span>Docs & Office</span>
              <span>·</span>
              <span>EPUB</span>
              <span>·</span>
              <span>SRT / VTT / ASS</span>
              <span>·</span>
              <span>ZIP / CBZ</span>
              <span>·</span>
              <span>CSV / XLSX / JSON</span>
            </div>
          </div>

          {/* Recent Conversions */}
          {recentHistory.length > 0 && (
            <div className="w-full max-w-xl space-y-2">
              <div className="flex items-center justify-between px-1">
                <span className="os-text-secondary flex items-center gap-1.5 text-[11.5px] font-semibold tracking-wide uppercase">
                  <Clock className="h-3.5 w-3.5" />
                  Recent conversions
                </span>
                <button
                  type="button"
                  onClick={onClearHistory}
                  className="os-text-tertiary text-[11.5px] hover:underline"
                >
                  Clear history
                </button>
              </div>
              <div className="os-card divide-y divide-[var(--border-divider)] overflow-hidden">
                {recentHistory.slice(0, 5).map((entry) => {
                  const sav = computeSavings(entry.inputBytes, entry.outputBytes);
                  return (
                    <div
                      key={entry.id}
                      className="flex items-center justify-between gap-3 px-3.5 py-2 text-[12.5px] hover:bg-[var(--bg-subtle)]"
                    >
                      <div className="min-w-0">
                        <div className="flex items-center gap-2">
                          <span className="truncate font-medium">{entry.sourceName}</span>
                          <ArrowRight className="os-text-tertiary h-3 w-3 shrink-0" />
                          <span className="mono font-semibold uppercase" style={{ color: "var(--accent)" }}>
                            {entry.targetFormat}
                          </span>
                        </div>
                        <div className="os-text-tertiary mono text-[11px]">
                          {formatBytes(entry.outputBytes)}
                          {sav.smaller && sav.percent > 0 ? ` (-${sav.percent}%)` : ""} ·{" "}
                          {entry.engineUsed}
                        </div>
                      </div>
                      <div className="flex shrink-0 items-center gap-1">
                        <button
                          type="button"
                          onClick={() => onPreviewFile(entry.outputPath)}
                          className="os-btn os-btn-subtle !min-h-[24px] !px-1.5"
                          title="Preview result"
                        >
                          <Eye className="h-3.5 w-3.5" />
                        </button>
                        <button
                          type="button"
                          onClick={() => onRevealFile(entry.outputPath)}
                          className="os-btn os-btn-subtle !min-h-[24px] !px-1.5"
                          title={revealLabel}
                        >
                          <FolderOpen className="h-3.5 w-3.5" style={{ color: "var(--accent)" }} />
                        </button>
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>
          )}
        </div>
      </div>
    );
  }

  const allWarnings =
    lastSummary?.results.flatMap((r) =>
      (r.warnings ?? []).map((w) => ({
        file: r.sourcePath.split(/[\\/]/).pop() ?? r.sourcePath,
        text: w,
      }))
    ) ?? [];

  return (
    <div className="flex flex-1 flex-col overflow-hidden">
      {/* Native CommandBar */}
      <div className="os-divider-b flex flex-wrap items-center justify-between gap-2 px-5 py-2.5">
        <div className="flex items-center gap-2">
          <button type="button" onClick={onPickFiles} className="os-btn" disabled={isConverting}>
            <Plus className="h-3.5 w-3.5" />
            Add files
          </button>

          {showMergeToggle && selectedTarget === "pdf" && (
            <button
              type="button"
              onClick={() => onUpdateOptions({ mergeOutput: !options.mergeOutput })}
              className="os-btn"
              style={
                options.mergeOutput
                  ? {
                      backgroundColor: "var(--accent-subtle)",
                      borderColor: "var(--accent-border)",
                      color: "var(--accent)",
                    }
                  : undefined
              }
            >
              <Layers className="h-3.5 w-3.5" />
              {options.mergeOutput ? "Combining into 1 PDF" : "Combine into 1 PDF"}
            </button>
          )}

          <button
            type="button"
            onClick={onClearAll}
            className="os-btn os-btn-subtle"
            disabled={isConverting}
          >
            <Trash2 className="h-3.5 w-3.5" />
            Clear
          </button>
        </div>

        <div className="os-text-secondary mono text-[12px]">
          {files.length} {files.length === 1 ? "item" : "items"} · {formatBytes(totalInputBytes)}
        </div>
      </div>

      {/* Scrollable Queue */}
      <div
        className="flex-1 overflow-y-auto px-5 py-4"
        style={
          isDragging
            ? {
                outline: "2px solid var(--accent)",
                outlineOffset: "-6px",
                backgroundColor: "var(--accent-subtle)",
              }
            : undefined
        }
      >
        <div className="space-y-3">
          {lastSummary && (
            <NativeInfoBar
              tone={
                lastSummary.cancelled
                  ? "warning"
                  : lastSummary.failed === 0 && allWarnings.length === 0
                    ? "success"
                    : "warning"
              }
              title={
                lastSummary.cancelled
                  ? `Cancelled — ${lastSummary.succeeded} of ${lastSummary.total} completed`
                  : lastSummary.failed === 0
                    ? `Converted ${lastSummary.succeeded} ${lastSummary.succeeded === 1 ? "file" : "files"} in ${lastSummary.totalDurationMs} ms`
                    : `Converted ${lastSummary.succeeded} of ${lastSummary.total} files (${lastSummary.failed} failed)`
              }
              subtitle={
                <span className="mono inline-flex flex-wrap items-center gap-1.5">
                  <span>{formatBytes(lastSummary.totalInputBytes)}</span>
                  <ArrowRight className="h-3 w-3" />
                  <span>{formatBytes(lastSummary.totalOutputBytes)}</span>
                  {(() => {
                    const sav = computeSavings(
                      lastSummary.totalInputBytes,
                      lastSummary.totalOutputBytes
                    );
                    if (sav.percent === 0) return null;
                    return (
                      <span
                        className="font-semibold"
                        style={{
                          color: sav.smaller ? "var(--success-fg)" : "var(--text-secondary)",
                        }}
                      >
                        ({sav.smaller ? `-${sav.percent}%` : `+${sav.percent}%`})
                      </span>
                    );
                  })()}
                </span>
              }
              action={
                <div className="flex items-center gap-1.5">
                  {lastSummary.results.find((r) => r.success && r.outputPaths.length > 0) && (
                    <>
                      <button
                        type="button"
                        className="os-btn"
                        onClick={() => {
                          const first = lastSummary.results.find(
                            (r) => r.success && r.outputPaths.length > 0
                          );
                          if (first) onPreviewFile(first.outputPaths[0]);
                        }}
                      >
                        <Eye className="h-3.5 w-3.5" />
                        Preview
                      </button>
                      <button
                        type="button"
                        className="os-btn"
                        onClick={() => {
                          const first = lastSummary.results.find(
                            (r) => r.success && r.outputPaths.length > 0
                          );
                          if (first) onRevealFile(first.outputPaths[0]);
                        }}
                      >
                        <FolderOpen className="h-3.5 w-3.5" />
                        {revealLabel}
                      </button>
                    </>
                  )}
                </div>
              }
            >
              {allWarnings.length > 0 && (
                <div
                  className="mt-2 space-y-1 border-t pt-2 text-[12px]"
                  style={{ borderColor: "var(--border-divider)", color: "var(--warning-fg)" }}
                >
                  {allWarnings.map((w, i) => (
                    <div key={`${w.file}-${i}`}>
                      <strong>Note ({w.file}):</strong> {w.text}
                    </div>
                  ))}
                </div>
              )}
              {lastSummary.results.some((r) => !r.success) && (
                <div
                  className="mt-2 space-y-1 border-t pt-2 text-[12px]"
                  style={{ borderColor: "var(--border-divider)", color: "var(--danger-fg)" }}
                >
                  {lastSummary.results
                    .filter((r) => !r.success)
                    .map((r) => (
                      <div key={r.sourcePath}>
                        <strong>{r.sourcePath.split(/[\\/]/).pop()}:</strong> {r.error}
                      </div>
                    ))}
                </div>
              )}
            </NativeInfoBar>
          )}

          {/* Details List with Queue Reorder + Preview */}
          <div className="os-card overflow-hidden">
            <div
              className="os-divider-b os-text-tertiary grid grid-cols-[1fr_68px_82px_auto] items-center gap-3 px-3.5 py-2 text-[11px] font-semibold tracking-wide uppercase"
              style={{ backgroundColor: "var(--bg-subtle)" }}
            >
              <span>Name {files.length > 1 ? "(order sets PDF page order)" : ""}</span>
              <span>Type</span>
              <span className="text-right">Size</span>
              <span className="w-[126px] text-right">Actions</span>
            </div>

            <div className="divide-y divide-[var(--border-divider)]">
              {files.map((file, idx) => {
                const itemRes = lastSummary?.results.find((r) => r.sourcePath === file.path);
                return (
                  <div
                    key={file.path}
                    tabIndex={0}
                    onKeyDown={(e) => {
                      if (e.altKey && e.key === "ArrowUp" && idx > 0) {
                        e.preventDefault();
                        onMoveFile(idx, idx - 1);
                      } else if (e.altKey && e.key === "ArrowDown" && idx < files.length - 1) {
                        e.preventDefault();
                        onMoveFile(idx, idx + 1);
                      }
                    }}
                    className="grid grid-cols-[1fr_68px_82px_auto] items-center gap-3 px-3.5 py-2.5 transition-colors hover:bg-[var(--bg-subtle)] focus:outline-none"
                  >
                    <div className="flex min-w-0 items-center gap-3">
                      {file.thumbnailDataUrl ? (
                        <img
                          src={file.thumbnailDataUrl}
                          alt={file.name}
                          className="h-8 w-8 shrink-0 rounded object-cover"
                          style={{ border: "1px solid var(--border-card)" }}
                        />
                      ) : (
                        <div
                          className="flex h-8 w-8 shrink-0 items-center justify-center rounded"
                          style={{ backgroundColor: "var(--bg-subtle)" }}
                        >
                          <CategoryGlyph category={file.category} />
                        </div>
                      )}
                      <div className="min-w-0">
                        <div className="truncate text-[13px] font-medium">{file.name}</div>
                        <div className="os-text-tertiary mono truncate text-[11px]">
                          {file.path}
                        </div>
                      </div>
                    </div>

                    <div>
                      <span
                        className="mono inline-block px-1.5 py-0.5 text-[11px] font-semibold uppercase"
                        style={{
                          backgroundColor: "var(--bg-subtle)",
                          border: "1px solid var(--border-card)",
                          borderRadius: "var(--radius-badge)",
                          color: "var(--text-secondary)",
                        }}
                      >
                        {file.extension}
                      </span>
                    </div>

                    <div className="mono text-right text-[12px]">
                      <div>{formatBytes(file.sizeBytes)}</div>
                      {itemRes?.success && (
                        <div className="text-[11px]" style={{ color: "var(--success-fg)" }}>
                          → {formatBytes(itemRes.outputBytes)}
                        </div>
                      )}
                    </div>

                    <div className="flex w-[126px] items-center justify-end gap-0.5">
                      {files.length > 1 && (
                        <>
                          <button
                            type="button"
                            disabled={idx === 0 || isConverting}
                            onClick={() => onMoveFile(idx, idx - 1)}
                            className="os-btn os-btn-subtle !min-h-[24px] !px-1"
                            title="Move up (Alt+Up)"
                            aria-label={`Move ${file.name} up`}
                          >
                            <ArrowUp className="os-text-secondary h-3 w-3" />
                          </button>
                          <button
                            type="button"
                            disabled={idx === files.length - 1 || isConverting}
                            onClick={() => onMoveFile(idx, idx + 1)}
                            className="os-btn os-btn-subtle !min-h-[24px] !px-1"
                            title="Move down (Alt+Down)"
                            aria-label={`Move ${file.name} down`}
                          >
                            <ArrowDown className="os-text-secondary h-3 w-3" />
                          </button>
                        </>
                      )}
                      {itemRes?.success && itemRes.outputPaths[0] && (
                        <>
                          <button
                            type="button"
                            onClick={() => onPreviewFile(itemRes.outputPaths[0])}
                            className="os-btn os-btn-subtle !min-h-[24px] !px-1"
                            title="Preview converted output"
                          >
                            <Eye className="h-3.5 w-3.5" />
                          </button>
                          <button
                            type="button"
                            onClick={() => onRevealFile(itemRes.outputPaths[0])}
                            className="os-btn os-btn-subtle !min-h-[24px] !px-1"
                            title={revealLabel}
                          >
                            <FolderOpen
                              className="h-3.5 w-3.5"
                              style={{ color: "var(--accent)" }}
                            />
                          </button>
                        </>
                      )}
                      <button
                        type="button"
                        disabled={isConverting}
                        onClick={() => onRemoveFile(file.path)}
                        className="os-btn os-btn-subtle !min-h-[24px] !px-1"
                        title={`Remove ${file.name}`}
                      >
                        <X className="os-text-secondary h-3.5 w-3.5" />
                      </button>
                    </div>
                  </div>
                );
              })}
            </div>
          </div>
        </div>
      </div>

      {/* Bottom Output Format & Primary CTA Bar */}
      <div className="os-divider-t px-5 py-3.5" style={{ backgroundColor: "var(--bg-card)" }}>
        <div className="mb-2 flex items-center justify-between gap-2">
          <span className="os-text-secondary text-[12px] font-medium">Output format</span>
          {selectedSuggestion && (
            <span className="os-text-tertiary mono text-[11px]">
              {selectedSuggestion.engine}
              {selectedSuggestion.hops.length > 2
                ? ` (${selectedSuggestion.hops.join(" → ").toUpperCase()})`
                : ""}
            </span>
          )}
        </div>

        <div className="flex flex-wrap gap-1.5">
          {targets.map((t) => {
            const active = selectedTarget === t.format;
            return (
              <button
                key={t.format}
                type="button"
                disabled={isConverting}
                onClick={() => {
                  if (t.available) {
                    onSelectTarget(t.format);
                  } else {
                    onOpenEngineHub();
                  }
                }}
                title={
                  t.available
                    ? `${t.engine} (Tier ${t.tier})`
                    : `Requires ${t.requiresEngine ?? "optional engine"} — open Local Engines`
                }
                className={`os-btn mono !min-h-[28px] !px-2.5 !text-[12px] ${
                  active ? "os-btn-primary" : ""
                }`}
                style={
                  !t.available
                    ? { opacity: 0.5 }
                    : !active && t.recommended
                      ? { borderColor: "var(--accent-border)" }
                      : undefined
                }
              >
                {!t.available && <Lock className="h-3 w-3" />}
                {t.label}
              </button>
            );
          })}
        </div>

        <div className="mt-3.5 flex items-center justify-between gap-3">
          <span className="os-text-tertiary truncate text-[12px]">
            {options.outputDir
              ? `Output folder: ${options.outputDir}`
              : options.replaceOriginal
                ? "Replace original enabled (moves source safely to Recycle Bin / Trash)"
                : "Output saves alongside each source file"}
          </span>

          <div className="flex shrink-0 items-center gap-2">
            {isConverting && (
              <button type="button" onClick={onCancelConvert} className="os-btn os-btn-danger">
                <Square className="h-3 w-3" />
                Cancel
              </button>
            )}
            <button
              type="button"
              disabled={!canExecute}
              onClick={onConvert}
              className="os-btn os-btn-primary !px-4"
            >
              {isConverting ? (
                <>
                  <Loader2 className="h-3.5 w-3.5 animate-spin" />
                  Converting…
                </>
              ) : selectedTarget === "zip" ? (
                `Pack ${files.length} ${files.length === 1 ? "file" : "files"} to ZIP`
              ) : options.mergeOutput && selectedTarget === "pdf" && files.length > 1 ? (
                `Combine ${files.length} files to PDF`
              ) : (
                `Convert ${files.length} ${files.length === 1 ? "file" : "files"} to ${
                  selectedTarget ? selectedTarget.toUpperCase() : "…"
                }`
              )}
            </button>
          </div>
        </div>
      </div>
    </div>
  );
};
