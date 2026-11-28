import { describe, it, expect } from "vitest";
import { cn } from "./utils";

describe("cn utility", () => {
  it("merges class names correctly", () => {
    expect(cn("px-2", "py-1")).toBe("px-2 py-1");
  });

  it("handles conditional classes", () => {
    const isHidden: boolean = false;
    const isVisible: boolean = true;
    expect(cn("px-2", isHidden && "py-1", isVisible && "text-sm")).toBe(
      "px-2 text-sm",
    );
  });

  it("handles tailwind class conflicts", () => {
    expect(cn("p-2", "p-4")).toBe("p-4");
  });
});
