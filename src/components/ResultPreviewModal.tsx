import React, { useEffect, useState } from "react";
import { Check, Copy, FolderOpen, X } from "lucide-react";
import type { FilePreview } from "../types";
import { formatBytes } from "../lib/formatUtils";
import type { OsStyle } from "./NativeControls";

interface ResultPreviewModalProps {
  osStyle: OsStyle;
  preview: FilePreview | null;
  onClose: () => void;
  onReveal: (path: string) => void;
}

export const ResultPreviewModal: React.FC<ResultPreviewModalProps> = ({
  osStyle,
  preview,
  onClose,
  onReveal,
}) => {
  const [copied, setCopied] = useState(false);

  useEffect(() => {
    if (!preview) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [preview, onClose]);

  if (!preview) return null;
  const isApple = osStyle === "apple";

  const handleCopyText = async () => {
    if (!preview.textContent) return;
    try {
      await navigator.clipboard.writeText(preview.textContent);
      setCopied(true);
      setTimeout(() => setCopied(false), 1600);
    } catch {
      // Ignore clipboard failures
    }
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-6"
      style={{ backgroundColor: "rgba(0, 0, 0, 0.45)" }}
      onClick={onClose}
    >
      <div
        className="flex max-h-[85vh] w-full max-w-3xl flex-col overflow-hidden"
        style={{
          backgroundColor: "var(--bg-card)",
          border: "1px solid var(--border-card)",
          borderRadius: "var(--radius-card)",
          boxShadow: "var(--shadow-flyout)",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="os-divider-b flex items-center justify-between gap-3 px-4 py-3">
          <div className="min-w-0">
            <div className="truncate text-[14px] font-semibold">{preview.name}</div>
            <div className="os-text-secondary mono mt-0.5 text-[11.5px]">
              .{preview.extension.toUpperCase()} · {formatBytes(preview.sizeBytes)}
              {preview.note ? ` · ${preview.note}` : ""}
            </div>
          </div>

          <div className="flex shrink-0 items-center gap-1.5">
            {preview.textContent && (
              <button type="button" onClick={handleCopyText} className="os-btn">
                {copied ? (
                  <>
                    <Check className="h-3.5 w-3.5" style={{ color: "var(--success-fg)" }} />
                    Copied
                  </>
                ) : (
                  <>
                    <Copy className="h-3.5 w-3.5" />
                    Copy text
                  </>
                )}
              </button>
            )}
            <button type="button" onClick={() => onReveal(preview.path)} className="os-btn">
              <FolderOpen className="h-3.5 w-3.5" />
              {isApple ? "Reveal in Finder" : "Open Folder"}
            </button>
            <button
              type="button"
              onClick={onClose}
              className="os-btn os-btn-subtle !min-h-[28px] !px-2"
              aria-label="Close preview"
            >
              <X className="h-4 w-4" />
            </button>
          </div>
        </div>

        {/* Body */}
        <div
          className="flex-1 overflow-auto p-5"
          style={{ backgroundColor: "var(--bg-content)" }}
        >
          {(preview.kind === "image" || preview.kind === "pdf") && preview.dataUrl ? (
            <div className="flex items-center justify-center">
              <img
                src={preview.dataUrl}
                alt={preview.name}
                className="max-h-[65vh] max-w-full rounded object-contain"
                style={{
                  border: "1px solid var(--border-card)",
                  boxShadow: "var(--shadow-card)",
                }}
              />
            </div>
          ) : preview.kind === "text" && preview.textContent !== null ? (
            <pre
              className="mono overflow-x-auto whitespace-pre-wrap break-words p-4 text-[12px] leading-relaxed"
              style={{
                backgroundColor: "var(--bg-card)",
                border: "1px solid var(--border-card)",
                borderRadius: "var(--radius-control)",
              }}
            >
              {preview.textContent}
            </pre>
          ) : (
            <div className="os-text-secondary py-12 text-center text-[13px]">
              {preview.note ?? "Preview is not available for this binary format."}
            </div>
          )}
        </div>
      </div>
    </div>
  );
};
