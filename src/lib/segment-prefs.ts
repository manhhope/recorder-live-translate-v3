// Gop dong hien thi: gioi han hop le cua tung thong so (khop CHECK cua cot settings.segment_* va `set_segment_prefs` o Rust).
import type { SegmentPrefs } from "./api.ts";

export const SEGMENT_LIMITS = {
  pauseSeconds: { min: 1, max: 30, step: 1 },
  maxWords: { min: 30, max: 120, step: 5 },
  maxDurationSeconds: { min: 20, max: 120, step: 5 },
} as const;

export const SEGMENT_DEFAULTS: SegmentPrefs = { mergeEnabled: true, pauseSeconds: 10, maxWords: 70, maxDurationSeconds: 60 };

/** Dua gia tri ve khoang hop le, lam tron theo buoc; khong phai so thi lay mac dinh. */
export function clampSegment(key: keyof typeof SEGMENT_LIMITS, v: number): number {
  const { min, max, step } = SEGMENT_LIMITS[key];
  if (!Number.isFinite(v)) return SEGMENT_DEFAULTS[key];
  const r = Math.round(v / step) * step;
  return Math.min(max, Math.max(min, r));
}
