import { expect, it } from "vitest";
import languageDirection from "./languageDirection.ts";

it("writes Hebrew from right to left", () => {
  // Exercise and verify
  expect(languageDirection("he")).toBe("rtl");
});

it.each(["de", "en", "es", "fr", "it", "lt", "pl", "pt"] as const)(
  "writes %s from left to right",
  (language) => {
    // Exercise and verify
    expect(languageDirection(language)).toBe("ltr");
  },
);
