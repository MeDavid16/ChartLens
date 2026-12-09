import { describe, expect, it } from "vitest";
import { normaliseDrag, MIN_DRAG } from "./selection";

describe("normaliseDrag", () => {
  it("returns positive size for a drag in any direction", () => {
    expect(normaliseDrag(100, 80, 20, 10)).toEqual({ x: 20, y: 10, w: 80, h: 70 });
    expect(normaliseDrag(20, 10, 100, 80)).toEqual({ x: 20, y: 10, w: 80, h: 70 });
    expect(normaliseDrag(100, 10, 20, 80)).toEqual({ x: 20, y: 10, w: 80, h: 70 });
  });
  it("treats a click as too small to capture", () => {
    const r = normaliseDrag(5, 5, 7, 6);
    expect(r.w < MIN_DRAG || r.h < MIN_DRAG).toBe(true);
  });
});
