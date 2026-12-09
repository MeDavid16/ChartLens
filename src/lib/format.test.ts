import { describe, expect, it } from "vitest";
import { classificationStyle, formatPrice, provenanceLabel, CLASSIFICATIONS } from "./format";

describe("classificationStyle", () => {
  it("gives every classification an icon and label so colour is never the only cue", () => {
    for (const c of CLASSIFICATIONS) {
      const s = classificationStyle(c);
      expect(s.icon.length).toBeGreaterThan(0);
      expect(s.label.length).toBeGreaterThan(0);
    }
    expect(classificationStyle("bullish").tone).toBe("bull");
    expect(classificationStyle("strongly_bearish").tone).toBe("bear");
    expect(classificationStyle("neutral").tone).toBe("mixed");
    expect(classificationStyle("insufficient_data")).toMatchObject({ tone: "none", icon: "?" });
  });
});

describe("formatPrice", () => {
  it("prefixes estimated prices", () => expect(formatPrice(137.5, "estimated")).toBe("≈137.50"));
  it("shows verified prices plainly", () => expect(formatPrice(1234.5, "visible")).toBe("1,234.50"));
  it("shows unknown for null", () => expect(formatPrice(null, "unknown")).toBe("Unknown"));
});

describe("provenanceLabel", () => {
  it("names every source", () => {
    expect(provenanceLabel("visible")).toBe("Read from chart");
    expect(provenanceLabel("estimated")).toBe("Estimated");
    expect(provenanceLabel("calculated")).toBe("Calculated");
    expect(provenanceLabel("external")).toBe("External");
    expect(provenanceLabel("unknown")).toBe("Unknown");
  });
});
