import { describe, expect, it } from "vitest";
import { levelLine } from "./overlay";

describe("levelLine", () => {
  it("dashes estimated levels and labels them with ≈", () => {
    const l = levelLine({ kind: "Support", price: 137.5, y: 0.6, provenance: "estimated", touches: 2 });
    expect(l).toEqual({ y: 0.6, dashed: true, label: "Support ≈137.50", tone: "bull" });
  });
  it("keeps verified levels solid", () => {
    expect(levelLine({ kind: "Resistance", price: 200, y: 0.1, provenance: "visible", touches: 1 }).dashed).toBe(false);
  });
  it("labels levels without a price by position only", () => {
    expect(levelLine({ kind: "Resistance", price: null, y: 0.2, provenance: "estimated", touches: 1 }).label).toBe("Resistance (no price)");
  });
});
