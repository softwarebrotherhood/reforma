import { describe, expect, it } from "vitest";
import {
  canOfferMergePdf,
  computeBatchTargets,
  computeSavings,
  formatBytes,
  reorderList,
} from "./formatUtils";
import type { FileInspection } from "../types";

const pngFile: FileInspection = {
  path: "/tmp/a.png",
  name: "a.png",
  extension: "png",
  category: "image",
  sizeBytes: 2_000_000,
  thumbnailDataUrl: null,
  suggestedTargets: [
    {
      format: "webp",
      label: "WEBP",
      engine: "Native Image",
      tier: 1,
      available: true,
      recommended: true,
      requiresEngine: null,
      hops: ["png", "webp"],
    },
    {
      format: "pdf",
      label: "PDF",
      engine: "Native PDF",
      tier: 1,
      available: true,
      recommended: true,
      requiresEngine: null,
      hops: ["png", "pdf"],
    },
    {
      format: "ico",
      label: "ICO",
      engine: "Native Image",
      tier: 1,
      available: true,
      recommended: false,
      requiresEngine: null,
      hops: ["png", "ico"],
    },
  ],
};

const mdFile: FileInspection = {
  path: "/tmp/notes.md",
  name: "notes.md",
  extension: "md",
  category: "document",
  sizeBytes: 4096,
  thumbnailDataUrl: null,
  suggestedTargets: [
    {
      format: "pdf",
      label: "PDF",
      engine: "Native Document → PDF",
      tier: 1,
      available: true,
      recommended: true,
      requiresEngine: null,
      hops: ["md", "pdf"],
    },
    {
      format: "html",
      label: "HTML",
      engine: "Native Document",
      tier: 1,
      available: true,
      recommended: true,
      requiresEngine: null,
      hops: ["md", "html"],
    },
  ],
};

describe("formatUtils", () => {
  it("formats byte sizes cleanly", () => {
    expect(formatBytes(0)).toBe("0 B");
    expect(formatBytes(512)).toBe("512 B");
    expect(formatBytes(1536)).toBe("1.5 KB");
    expect(formatBytes(2 * 1024 * 1024)).toBe("2.0 MB");
  });

  it("computes size savings percentage accurately", () => {
    const res = computeSavings(1000, 250);
    expect(res.smaller).toBe(true);
    expect(res.percent).toBe(75);
    expect(res.deltaBytes).toBe(750);
  });

  it("computes shared targets for mixed batches", () => {
    const targets = computeBatchTargets([pngFile, mdFile]);
    expect(targets.map((t) => t.format)).toEqual(["pdf"]);
  });

  it("offers Merge PDF for multi-image batches but not mixed image+md", () => {
    expect(canOfferMergePdf([pngFile, { ...pngFile, path: "/tmp/b.png" }])).toBe(true);
    expect(canOfferMergePdf([pngFile, mdFile])).toBe(false);
  });

  it("reorders queue items deterministically", () => {
    expect(reorderList(["a", "b", "c"], 2, 0)).toEqual(["c", "a", "b"]);
    expect(reorderList(["a", "b", "c"], 0, 1)).toEqual(["b", "a", "c"]);
    expect(reorderList(["a", "b"], 0, 5)).toEqual(["a", "b"]);
  });
});
