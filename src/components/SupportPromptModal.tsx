import React, { useEffect } from "react";
import { Coffee, Heart, Star, X } from "lucide-react";
import { DONATE_URL, GITHUB_REPO_URL } from "../lib/preferences";
import { openExternalUrl } from "../lib/tauriApi";
import { BrandMark } from "./NativeControls";

interface SupportPromptModalProps {
  open: boolean;
  onRemindLater: () => void;
  onDismissForever: () => void;
}

/**
 * Polite, non-intrusive support dialog styled natively for Fluent 2 / Apple HIG / Adwaita.
 * Highlights the Donate CTA prominently above the smaller 5-Star GitHub action.
 */
export const SupportPromptModal: React.FC<SupportPromptModalProps> = ({
  open,
  onRemindLater,
  onDismissForever,
}) => {
  useEffect(() => {
    if (!open) return;
    const onKey = (e: KeyboardEvent) => {
      if (e.key === "Escape") onRemindLater();
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [open, onRemindLater]);

  if (!open) return null;

  const handleDonate = () => {
    void openExternalUrl(DONATE_URL);
    onDismissForever();
  };

  const handleStarGithub = () => {
    void openExternalUrl(GITHUB_REPO_URL);
    onDismissForever();
  };

  return (
    <div
      className="fixed inset-0 z-50 flex items-center justify-center p-5"
      style={{ backgroundColor: "rgba(0, 0, 0, 0.42)" }}
      onClick={onRemindLater}
      role="dialog"
      aria-modal="true"
      aria-labelledby="support-dialog-title"
    >
      <div
        className="w-full max-w-[420px] overflow-hidden"
        style={{
          backgroundColor: "var(--bg-card)",
          border: "1px solid var(--border-card)",
          borderRadius: "var(--radius-card)",
          boxShadow: "var(--shadow-flyout)",
        }}
        onClick={(e) => e.stopPropagation()}
      >
        {/* Header */}
        <div className="flex items-start justify-between gap-3 px-5 pt-5 pb-2">
          <div className="flex items-center gap-3">
            <BrandMark size={30} />
            <div>
              <h2 id="support-dialog-title" className="text-[15.5px] font-semibold leading-snug">
                Glad Reforma helped you!
              </h2>
              <p className="os-text-tertiary text-[11.5px]">Free & open-source by SoftwareBrotherHood</p>
            </div>
          </div>
          <button
            type="button"
            onClick={onRemindLater}
            className="os-btn os-btn-subtle !min-h-[26px] !px-1.5"
            aria-label="Close dialog"
          >
            <X className="os-text-secondary h-4 w-4" />
          </button>
        </div>

        {/* Polite Body */}
        <div className="px-5 py-3">
          <p className="os-text-secondary text-[13px] leading-relaxed">
            Reforma runs 100% locally with zero ads, zero paywalls, and zero tracking. If it saves
            you time, would you kindly consider buying us a coffee on Ko-fi or giving us 5 stars on
            GitHub?
          </p>

          {/* Action Hierarchy: Prominent Donate button larger than 5-Star GitHub button */}
          <div className="mt-5 flex flex-col items-center gap-2.5">
            <button
              type="button"
              onClick={handleDonate}
              className="os-btn os-btn-primary w-full !min-h-[42px] !px-5 !text-[14px] !font-semibold"
            >
              <Coffee className="h-4 w-4" />
              Donate on Ko-fi
              <Heart className="h-3.5 w-3.5 opacity-90" />
            </button>

            <button
              type="button"
              onClick={handleStarGithub}
              className="os-btn !min-h-[28px] !px-3.5 !text-[12px]"
            >
              <span className="inline-flex items-center gap-0.5" style={{ color: "var(--warning-fg)" }}>
                <Star className="h-3 w-3 fill-current" />
                <Star className="h-3 w-3 fill-current" />
                <Star className="h-3 w-3 fill-current" />
                <Star className="h-3 w-3 fill-current" />
                <Star className="h-3 w-3 fill-current" />
              </span>
              <span>Give 5 Stars on GitHub</span>
            </button>
          </div>
        </div>

        {/* Respectful Dismissal Footer */}
        <div
          className="os-divider-t mt-2 flex items-center justify-between px-5 py-3 text-[12px]"
          style={{ backgroundColor: "var(--bg-subtle)" }}
        >
          <button
            type="button"
            onClick={onDismissForever}
            className="os-text-tertiary cursor-pointer hover:underline"
          >
            Don&apos;t show again
          </button>
          <button
            type="button"
            onClick={onRemindLater}
            className="os-text-secondary cursor-pointer font-medium hover:underline"
          >
            Maybe later
          </button>
        </div>
      </div>
    </div>
  );
};
