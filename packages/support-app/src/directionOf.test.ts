import { expect, it } from "vitest";
import directionOf from "./directionOf.ts";

it("writes Hebrew from right to left", () => {
  // Exercise and verify
  expect(directionOf("he")).toBe("rtl");
});

it.each(["it", "en", "lt", "es", "fr", "de", "pt", "pl"] as const)(
  "writes the language %s from left to right",
  (language) => {
    // Exercise and verify
    expect(directionOf(language)).toBe("ltr");
  },
);
