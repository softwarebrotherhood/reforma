import type { BatchConversionSummary, RecentConversionEntry } from "../types";

export const DONATE_URL = "https://ko-fi.com/softwarebrotherhood";
export const GITHUB_REPO_URL = "https://github.com/softwarebrotherhood/reforma";

const TARGET_MEMORY_KEY = "reforma.targetByExt";
const LAST_OUTPUT_DIR_KEY = "reforma.lastOutputDir";
const HISTORY_KEY = "reforma.recentHistory";
const SUPPORT_PROMPT_KEY = "reforma.supportPrompt";
const MAX_HISTORY = 24;

export interface SupportPromptState {
  conversionsCount: number;
  dismissedForever: boolean;
  nextPromptAt: number;
}

const DEFAULT_SUPPORT_STATE: SupportPromptState = {
  conversionsCount: 0,
  dismissedForever: false,
  nextPromptAt: 1, // Show politely after the user's 1st successful conversion
};

export function loadSupportPromptState(): SupportPromptState {
  try {
    const raw = localStorage.getItem(SUPPORT_PROMPT_KEY);
    if (!raw) return { ...DEFAULT_SUPPORT_STATE };
    const parsed = JSON.parse(raw) as Partial<SupportPromptState>;
    return {
      conversionsCount: parsed.conversionsCount ?? 0,
      dismissedForever: parsed.dismissedForever ?? false,
      nextPromptAt: parsed.nextPromptAt ?? 1,
    };
  } catch {
    return { ...DEFAULT_SUPPORT_STATE };
  }
}

export function saveSupportPromptState(state: SupportPromptState): void {
  try {
    localStorage.setItem(SUPPORT_PROMPT_KEY, JSON.stringify(state));
  } catch {
    // Ignore storage errors
  }
}

/**
 * Advances the successful conversion counter and returns true if we should politely display the support prompt.
 */
export function recordConversionAndShouldPrompt(): boolean {
  const state = loadSupportPromptState();
  state.conversionsCount += 1;
  const shouldShow =
    !state.dismissedForever && state.conversionsCount >= state.nextPromptAt;
  if (shouldShow) {
    // Schedule next gentle reminder far ahead unless dismissed forever
    state.nextPromptAt = state.conversionsCount + 12;
  }
  saveSupportPromptState(state);
  return shouldShow;
}

export function snoozeSupportPrompt(): void {
  const state = loadSupportPromptState();
  state.nextPromptAt = state.conversionsCount + 12;
  saveSupportPromptState(state);
}

export function dismissSupportPromptForever(): void {
  const state = loadSupportPromptState();
  state.dismissedForever = true;
  saveSupportPromptState(state);
}

export function getTargetMemory(): Record<string, string> {
  try {
    const raw = localStorage.getItem(TARGET_MEMORY_KEY);
    return raw ? (JSON.parse(raw) as Record<string, string>) : {};
  } catch {
    return {};
  }
}

export function rememberTargetForExtension(ext: string, targetFormat: string): void {
  if (!ext || !targetFormat) return;
  try {
    const map = getTargetMemory();
    map[ext.toLowerCase()] = targetFormat.toLowerCase();
    localStorage.setItem(TARGET_MEMORY_KEY, JSON.stringify(map));
  } catch {
    // Ignore storage quota errors
  }
}

export function getRememberedTarget(ext: string): string | null {
  const map = getTargetMemory();
  return map[ext.toLowerCase()] ?? null;
}

export function getLastOutputDir(): string | null {
  try {
    const v = localStorage.getItem(LAST_OUTPUT_DIR_KEY);
    return v && v.trim() ? v : null;
  } catch {
    return null;
  }
}

export function saveLastOutputDir(dir: string | null): void {
  try {
    if (dir && dir.trim()) {
      localStorage.setItem(LAST_OUTPUT_DIR_KEY, dir);
    } else {
      localStorage.removeItem(LAST_OUTPUT_DIR_KEY);
    }
  } catch {
    // Ignore storage errors
  }
}

export function loadRecentHistory(): RecentConversionEntry[] {
  try {
    const raw = localStorage.getItem(HISTORY_KEY);
    return raw ? (JSON.parse(raw) as RecentConversionEntry[]) : [];
  } catch {
    return [];
  }
}

export function recordSummaryInHistory(summary: BatchConversionSummary): RecentConversionEntry[] {
  const existing = loadRecentHistory();
  const now = Date.now();
  const fresh: RecentConversionEntry[] = [];

  for (const item of summary.results) {
    if (!item.success || item.outputPaths.length === 0) continue;
    const sourceName = item.sourcePath.split(/[\\/]/).pop() || item.sourcePath;
    fresh.push({
      id: `${now}-${Math.random().toString(36).slice(2, 8)}`,
      timestamp: now,
      sourceName,
      outputPath: item.outputPaths[0],
      targetFormat: item.targetFormat,
      inputBytes: item.inputBytes,
      outputBytes: item.outputBytes,
      engineUsed: item.engineUsed,
    });
  }

  const next = [...fresh, ...existing].slice(0, MAX_HISTORY);
  try {
    localStorage.setItem(HISTORY_KEY, JSON.stringify(next));
  } catch {
    // Ignore storage errors
  }
  return next;
}

export function clearRecentHistory(): void {
  try {
    localStorage.removeItem(HISTORY_KEY);
  } catch {
    // Ignore storage errors
  }
}
