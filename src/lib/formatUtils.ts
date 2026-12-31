import type {
  ConversionPreset,
  FileInspection,
  TargetSuggestion,
} from "../types";

export const SMART_PRESETS: ConversionPreset[] = [
  {
    id: "web-webp",
    name: "Web Optimize",
    description: "Convert to crisp WebP, max 1920px, strip EXIF/GPS metadata",
    targetFormat: "webp",
    badge: "IMAGE",
    appliesTo: ["image", "vector"],
    options: { quality: 82, maxWidth: 1920, targetSizeKb: null, stripMetadata: true, mergeOutput: false },
  },
  {
    id: "shrink-discord",
    name: "Shrink for Discord (≤ 8 MB)",
    description: "Fit image cleanly under 8 MB for chat/upload limits",
    targetFormat: "jpg",
    badge: "SHRINK",
    appliesTo: ["image", "vector"],
    options: { targetSizeKb: 8000, stripMetadata: true, mergeOutput: false },
  },
  {
    id: "shrink-web-250",
    name: "Web Thumbnail (≤ 250 KB)",
    description: "Fit image cleanly under 250 KB for fast web loading",
    targetFormat: "jpg",
    badge: "SHRINK",
    appliesTo: ["image", "vector"],
    options: { targetSizeKb: 250, stripMetadata: true, mergeOutput: false },
  },
  {
    id: "combine-pdf",
    name: "Combine into 1 PDF",
    description: "Pack all images or PDFs into a single clean A4 PDF",
    targetFormat: "pdf",
    badge: "PDF",
    appliesTo: ["image", "vector", "pdf"],
    options: { quality: 88, mergeOutput: true },
  },
  {
    id: "favicon-ico",
    name: "App Icon Pack",
    description: "Multi-size 16–256px Windows/Web .ico bundle",
    targetFormat: "ico",
    badge: "ICON",
    appliesTo: ["image", "vector"],
    options: { svgScale: 400, mergeOutput: false },
  },
  {
    id: "pdf-png-hq",
    name: "PDF → HD Images",
    description: "Rasterize PDF pages locally at 200 DPI PNG",
    targetFormat: "png",
    badge: "PDF",
    appliesTo: ["pdf"],
    options: { pdfDpi: 200, mergeOutput: false },
  },
  {
    id: "doc-to-epub",
    name: "Publish E-Book (.epub)",
    description: "Convert Markdown, HTML, or text into a valid EPUB 3 book",
    targetFormat: "epub",
    badge: "EBOOK",
    appliesTo: ["document"],
    options: { mergeOutput: false },
  },
  {
    id: "data-to-xlsx",
    name: "Spreadsheet Export",
    description: "Convert CSV, JSON, YAML, or TOML into styled Excel (.xlsx)",
    targetFormat: "xlsx",
    badge: "DATA",
    appliesTo: ["data"],
    options: { prettyData: true, mergeOutput: false },
  },
  {
    id: "pack-zip",
    name: "Pack Archive (.zip)",
    description: "Bundle all queued files into one compressed ZIP archive",
    targetFormat: "zip",
    badge: "ZIP",
    appliesTo: ["image", "vector", "pdf", "document", "ebook", "subtitle", "data"],
    options: { mergeOutput: false },
  },
];

export function formatBytes(bytes: number): string {
  if (!Number.isFinite(bytes) || bytes <= 0) return "0 B";
  const units = ["B", "KB", "MB", "GB"];
  const idx = Math.min(
    Math.floor(Math.log(bytes) / Math.log(1024)),
    units.length - 1
  );
  const value = bytes / Math.pow(1024, idx);
  return `${value >= 100 || idx === 0 ? value.toFixed(0) : value.toFixed(1)} ${units[idx]}`;
}

export function computeSavings(inputBytes: number, outputBytes: number): {
  deltaBytes: number;
  percent: number;
  smaller: boolean;
} {
  if (inputBytes <= 0 || outputBytes <= 0) {
    return { deltaBytes: 0, percent: 0, smaller: false };
  }
  const deltaBytes = inputBytes - outputBytes;
  const percent = Math.round((Math.abs(deltaBytes) / inputBytes) * 100);
  return {
    deltaBytes,
    percent,
    smaller: deltaBytes > 0,
  };
}

/**
 * Computes the best shared target formats across a batch of inspected files.
 */
export function computeBatchTargets(files: FileInspection[]): TargetSuggestion[] {
  if (files.length === 0) return [];
  if (files.length === 1) return files[0].suggestedTargets;

  const counts = new Map<
    string,
    { item: TargetSuggestion; supportCount: number; recCount: number }
  >();

  for (const file of files) {
    const seen = new Set<string>();
    for (const t of file.suggestedTargets) {
      if (seen.has(t.format)) continue;
      seen.add(t.format);
      const existing = counts.get(t.format);
      if (!existing) {
        counts.set(t.format, {
          item: { ...t },
          supportCount: 1,
          recCount: t.recommended ? 1 : 0,
        });
      } else {
        existing.supportCount += 1;
        if (t.recommended) existing.recCount += 1;
        if (!t.available) existing.item.available = false;
        existing.item.tier = Math.max(existing.item.tier, t.tier);
      }
    }
  }

  const allCount = files.length;
  const merged = Array.from(counts.values()).filter(
    (entry) => entry.supportCount === allCount
  );
  const pool = merged.length > 0 ? merged : Array.from(counts.values());

  return pool
    .sort((a, b) => {
      if (b.supportCount !== a.supportCount) return b.supportCount - a.supportCount;
      if (b.recCount !== a.recCount) return b.recCount - a.recCount;
      if (Number(b.item.available) !== Number(a.item.available)) {
        return Number(b.item.available) - Number(a.item.available);
      }
      if (a.item.tier !== b.item.tier) return a.item.tier - b.item.tier;
      return a.item.format.localeCompare(b.item.format);
    })
    .map((entry) => ({
      ...entry.item,
      recommended: entry.recCount > 0,
    }));
}

export function canOfferMergePdf(files: FileInspection[]): boolean {
  if (files.length < 2) return false;
  const allImages = files.every(
    (f) => f.category === "image" || f.category === "vector"
  );
  const allPdfs = files.every((f) => f.category === "pdf");
  return allImages || allPdfs;
}

export function reorderList<T>(items: T[], fromIndex: number, toIndex: number): T[] {
  if (
    fromIndex < 0 ||
    toIndex < 0 ||
    fromIndex >= items.length ||
    toIndex >= items.length ||
    fromIndex === toIndex
  ) {
    return items;
  }
  const copy = [...items];
  const [moved] = copy.splice(fromIndex, 1);
  copy.splice(toIndex, 0, moved);
  return copy;
}
