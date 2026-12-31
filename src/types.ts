export type FileCategory =
  | "image"
  | "vector"
  | "pdf"
  | "document"
  | "ebook"
  | "subtitle"
  | "archive"
  | "data"
  | "unknown";

export interface TargetSuggestion {
  format: string;
  label: string;
  engine: string;
  tier: number;
  available: boolean;
  recommended: boolean;
  requiresEngine: string | null;
  hops: string[];
}

export interface FileInspection {
  path: string;
  name: string;
  extension: string;
  category: FileCategory;
  sizeBytes: number;
  suggestedTargets: TargetSuggestion[];
  thumbnailDataUrl: string | null;
}

export interface ConversionOptions {
  quality: number;
  maxWidth: number | null;
  maxHeight: number | null;
  targetSizeKb: number | null;
  svgScale: number;
  stripMetadata: boolean;
  mergeOutput: boolean;
  pageRange: string | null;
  pdfDpi: number;
  prettyData: boolean;
  csvDelimiter: string;
  outputDir: string | null;
  overwrite: boolean;
  replaceOriginal: boolean;
  filenameSuffix: string | null;
}

export interface ConversionRequest {
  files: string[];
  targetFormat: string;
  options: ConversionOptions;
}

export interface ConversionItemResult {
  sourcePath: string;
  outputPaths: string[];
  targetFormat: string;
  engineUsed: string;
  success: boolean;
  error: string | null;
  warnings: string[];
  inputBytes: number;
  outputBytes: number;
  durationMs: number;
}

export interface BatchConversionSummary {
  total: number;
  succeeded: number;
  failed: number;
  cancelled: boolean;
  totalInputBytes: number;
  totalOutputBytes: number;
  totalDurationMs: number;
  results: ConversionItemResult[];
}

export interface EngineStatus {
  id: string;
  name: string;
  tier: number;
  available: boolean;
  version: string | null;
  binaryPath: string | null;
  description: string;
  unlockedFormats: string[];
  installHints: Record<string, string>;
  websiteUrl: string;
}

export interface OsMenuStatus {
  platform: string;
  installed: boolean;
  supportedTargets: string[];
  details: string;
  requiresAdmin: boolean;
  installedPaths: string[];
}

export interface FilePreview {
  path: string;
  name: string;
  extension: string;
  kind: "image" | "pdf" | "text" | "unsupported";
  sizeBytes: number;
  dataUrl: string | null;
  textContent: string | null;
  truncated: boolean;
  note: string | null;
}

export interface AgentSkillTarget {
  id: string;
  name: string;
  skillsDir: string;
  installed: boolean;
  skillPath: string;
}

export interface PortableStatus {
  isPortable: boolean;
  dataDir: string;
  markerPath: string;
}

export interface PlatformInfo {
  os: string;
  arch: string;
  version: string;
  shortcut: string;
}

export interface RecentConversionEntry {
  id: string;
  timestamp: number;
  sourceName: string;
  outputPath: string;
  targetFormat: string;
  inputBytes: number;
  outputBytes: number;
  engineUsed: string;
}

export interface ConversionPreset {
  id: string;
  name: string;
  description: string;
  targetFormat: string;
  badge: string;
  appliesTo: FileCategory[];
  options: Partial<ConversionOptions>;
}

export const DEFAULT_OPTIONS: ConversionOptions = {
  quality: 85,
  maxWidth: null,
  maxHeight: null,
  targetSizeKb: null,
  svgScale: 200,
  stripMetadata: true,
  mergeOutput: false,
  pageRange: null,
  pdfDpi: 150,
  prettyData: true,
  csvDelimiter: ",",
  outputDir: null,
  overwrite: false,
  replaceOriginal: false,
  filenameSuffix: null,
};
