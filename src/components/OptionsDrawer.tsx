import React from "react";
import { FolderOutput, RotateCcw } from "lucide-react";
import type { ConversionOptions, ConversionPreset, FileInspection } from "../types";
import { DEFAULT_OPTIONS } from "../types";
import { canOfferMergePdf, SMART_PRESETS } from "../lib/formatUtils";
import { NativeSegmented, NativeToggle, type OsStyle } from "./NativeControls";

interface OptionsDrawerProps {
  osStyle: OsStyle;
  files: FileInspection[];
  selectedTarget: string | null;
  options: ConversionOptions;
  onUpdateOptions: (patch: Partial<ConversionOptions>) => void;
  onApplyPreset: (preset: ConversionPreset) => void;
  onPickOutputDir: () => void;
}

const SHRINK_TARGETS: Array<{ label: string; kb: number | null }> = [
  { label: "Off", kb: null },
  { label: "250 KB", kb: 250 },
  { label: "2 MB", kb: 2048 },
  { label: "8 MB", kb: 8000 },
  { label: "16 MB", kb: 16000 },
];

export const OptionsDrawer: React.FC<OptionsDrawerProps> = ({
  osStyle,
  files,
  selectedTarget,
  options,
  onUpdateOptions,
  onApplyPreset,
  onPickOutputDir,
}) => {
  const hasImages = files.some((f) => f.category === "image" || f.category === "vector");
  const hasSvg = files.some((f) => f.extension === "svg");
  const hasPdf = files.some((f) => f.category === "pdf") || selectedTarget === "pdf";
  const hasData = files.some((f) => f.category === "data");
  const showMerge = canOfferMergePdf(files) && selectedTarget === "pdf";

  return (
    <aside
      className="os-divider-l flex w-[284px] shrink-0 flex-col overflow-y-auto px-4 py-4"
      style={{ backgroundColor: "var(--bg-card)" }}
    >
      <div className="mb-3.5 flex items-center justify-between">
        <span className="text-[13px] font-semibold">Inspector</span>
        <button
          type="button"
          onClick={() => onUpdateOptions(DEFAULT_OPTIONS)}
          className="os-btn os-btn-subtle !min-h-[24px] !px-2 !text-[11.5px]"
          title="Reset all conversion options"
        >
          <RotateCcw className="h-3 w-3" />
          Reset
        </button>
      </div>

      {/* Presets Selector */}
      <div className="os-divider-b pb-4">
        <label className="os-text-secondary mb-1.5 block text-[11.5px] font-semibold tracking-wide uppercase">
          Quick preset
        </label>
        <select
          defaultValue=""
          onChange={(e) => {
            const preset = SMART_PRESETS.find((p) => p.id === e.target.value);
            if (preset) onApplyPreset(preset);
            e.target.value = "";
          }}
          className="os-input w-full cursor-pointer"
        >
          <option value="" disabled>
            Apply a preset…
          </option>
          {SMART_PRESETS.map((p) => (
            <option key={p.id} value={p.id}>
              {p.name} ({p.targetFormat.toUpperCase()})
            </option>
          ))}
        </select>
      </div>

      {/* Image & Vector */}
      {(hasImages || files.length === 0) && (
        <div className="os-divider-b space-y-3 py-4">
          <div className="os-text-secondary text-[11.5px] font-semibold tracking-wide uppercase">
            Image & Vector
          </div>

          <div>
            <div className="mb-1.5 flex items-center justify-between text-[12.5px]">
              <span>Quality</span>
              <span className="mono os-text-secondary text-[12px]">{options.quality}%</span>
            </div>
            <input
              type="range"
              min={10}
              max={100}
              value={options.quality}
              onChange={(e) => onUpdateOptions({ quality: Number(e.target.value) })}
              className="os-slider"
            />
          </div>

          {/* Target-Size Shrink */}
          <div>
            <div className="mb-1.5 flex items-center justify-between text-[12px]">
              <span className="os-text-secondary">Fit under target size</span>
              {options.targetSizeKb && (
                <span className="mono text-[11.5px]" style={{ color: "var(--accent)" }}>
                  ≤ {options.targetSizeKb} KB
                </span>
              )}
            </div>
            <div className="flex flex-wrap gap-1">
              {SHRINK_TARGETS.map((preset) => {
                const active = options.targetSizeKb === preset.kb;
                return (
                  <button
                    key={preset.label}
                    type="button"
                    onClick={() => onUpdateOptions({ targetSizeKb: preset.kb })}
                    className={`os-btn mono !min-h-[24px] !px-2 !text-[11px] ${
                      active ? "os-btn-primary" : ""
                    }`}
                  >
                    {preset.label}
                  </button>
                );
              })}
            </div>
            <input
              type="number"
              min={10}
              placeholder="Custom limit in KB (e.g. 500)"
              value={options.targetSizeKb ?? ""}
              onChange={(e) =>
                onUpdateOptions({
                  targetSizeKb: e.target.value ? Number(e.target.value) : null,
                })
              }
              className="os-input mono mt-1.5 w-full"
            />
          </div>

          <div className="grid grid-cols-2 gap-2">
            <div>
              <label className="os-text-secondary mb-1 block text-[11.5px]">Max width (px)</label>
              <input
                type="number"
                placeholder="Auto"
                value={options.maxWidth ?? ""}
                onChange={(e) =>
                  onUpdateOptions({
                    maxWidth: e.target.value ? Number(e.target.value) : null,
                  })
                }
                className="os-input mono w-full"
              />
            </div>
            <div>
              <label className="os-text-secondary mb-1 block text-[11.5px]">Max height (px)</label>
              <input
                type="number"
                placeholder="Auto"
                value={options.maxHeight ?? ""}
                onChange={(e) =>
                  onUpdateOptions({
                    maxHeight: e.target.value ? Number(e.target.value) : null,
                  })
                }
                className="os-input mono w-full"
              />
            </div>
          </div>

          {hasSvg && (
            <div>
              <div className="mb-1.5 flex items-center justify-between text-[12.5px]">
                <span>SVG render scale</span>
                <span className="mono os-text-secondary text-[12px]">{options.svgScale}%</span>
              </div>
              <input
                type="range"
                min={50}
                max={400}
                step={25}
                value={options.svgScale}
                onChange={(e) => onUpdateOptions({ svgScale: Number(e.target.value) })}
                className="os-slider"
              />
            </div>
          )}

          <div className="flex items-center justify-between gap-2 pt-0.5">
            <div>
              <div className="text-[12.5px]">Strip EXIF / GPS</div>
              <div className="os-text-tertiary text-[11px]">Remove camera metadata</div>
            </div>
            <NativeToggle
              osStyle={osStyle}
              checked={options.stripMetadata}
              onChange={(v) => onUpdateOptions({ stripMetadata: v })}
              label="Strip EXIF and GPS metadata"
            />
          </div>
        </div>
      )}

      {/* PDF Options */}
      {hasPdf && (
        <div className="os-divider-b space-y-3 py-4">
          <div className="os-text-secondary text-[11.5px] font-semibold tracking-wide uppercase">
            PDF
          </div>

          {showMerge && (
            <div className="flex items-center justify-between gap-2">
              <div>
                <div className="text-[12.5px]">Combine into 1 PDF</div>
                <div className="os-text-tertiary text-[11px]">Follows queue order</div>
              </div>
              <NativeToggle
                osStyle={osStyle}
                checked={options.mergeOutput}
                onChange={(v) => onUpdateOptions({ mergeOutput: v })}
                label="Combine into single PDF"
              />
            </div>
          )}

          <div>
            <label className="os-text-secondary mb-1 block text-[11.5px]">Page range</label>
            <input
              type="text"
              placeholder="All pages (e.g. 1-3, 5)"
              value={options.pageRange ?? ""}
              onChange={(e) =>
                onUpdateOptions({
                  pageRange: e.target.value.trim() ? e.target.value : null,
                })
              }
              className="os-input mono w-full"
            />
          </div>

          <div>
            <div className="mb-1.5 flex items-center justify-between text-[12px]">
              <span className="os-text-secondary">Raster DPI</span>
              <span className="mono os-text-tertiary">{options.pdfDpi}</span>
            </div>
            <NativeSegmented
              fullWidth
              value={options.pdfDpi}
              onChange={(dpi) => onUpdateOptions({ pdfDpi: dpi })}
              options={[
                { value: 72, label: "72" },
                { value: 150, label: "150" },
                { value: 200, label: "200" },
                { value: 300, label: "300" },
              ]}
            />
          </div>
        </div>
      )}

      {/* Structured Data */}
      {hasData && (
        <div className="os-divider-b space-y-3 py-4">
          <div className="os-text-secondary text-[11.5px] font-semibold tracking-wide uppercase">
            Data & Spreadsheets
          </div>

          <div className="flex items-center justify-between gap-2">
            <span className="text-[12.5px]">Pretty-print output</span>
            <NativeToggle
              osStyle={osStyle}
              checked={options.prettyData}
              onChange={(v) => onUpdateOptions({ prettyData: v })}
              label="Pretty-print structured output"
            />
          </div>

          <div>
            <label className="os-text-secondary mb-1.5 block text-[11.5px]">CSV delimiter</label>
            <NativeSegmented
              fullWidth
              value={options.csvDelimiter}
              onChange={(delim) => onUpdateOptions({ csvDelimiter: delim })}
              options={[
                { value: ",", label: "Comma ," },
                { value: ";", label: "Semi ;" },
                { value: "\t", label: "Tab" },
              ]}
            />
          </div>
        </div>
      )}

      {/* Output Settings */}
      <div className="space-y-3 pt-4">
        <div className="os-text-secondary text-[11.5px] font-semibold tracking-wide uppercase">
          Destination
        </div>

        <button
          type="button"
          onClick={onPickOutputDir}
          className="os-btn w-full justify-start"
        >
          <FolderOutput className="os-text-secondary h-3.5 w-3.5 shrink-0" />
          <span className="truncate">
            {options.outputDir ? options.outputDir : "Same folder as source"}
          </span>
        </button>

        {options.outputDir && (
          <button
            type="button"
            onClick={() => onUpdateOptions({ outputDir: null })}
            className="text-[11.5px] hover:underline"
            style={{ color: "var(--accent)" }}
          >
            Reset to source folder
          </button>
        )}

        <div>
          <label className="os-text-secondary mb-1 block text-[11.5px]">Filename suffix</label>
          <input
            type="text"
            placeholder="None (e.g. _web)"
            value={options.filenameSuffix ?? ""}
            onChange={(e) =>
              onUpdateOptions({
                filenameSuffix: e.target.value ? e.target.value : null,
              })
            }
            className="os-input mono w-full"
          />
        </div>

        <div className="flex items-center justify-between gap-2 pt-0.5">
          <span className="text-[12.5px]">Overwrite existing</span>
          <NativeToggle
            osStyle={osStyle}
            checked={options.overwrite}
            onChange={(v) => onUpdateOptions({ overwrite: v })}
            label="Overwrite existing files"
          />
        </div>

        <div className="flex items-center justify-between gap-2 pt-0.5">
          <div>
            <div className="text-[12.5px]">Replace original</div>
            <div className="os-text-tertiary text-[11px]">Moves source to Recycle Bin / Trash</div>
          </div>
          <NativeToggle
            osStyle={osStyle}
            checked={options.replaceOriginal}
            onChange={(v) => onUpdateOptions({ replaceOriginal: v })}
            label="Replace original safely via Recycle Bin or Trash"
          />
        </div>
      </div>
    </aside>
  );
};
