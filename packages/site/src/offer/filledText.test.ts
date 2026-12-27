import { expect, it } from "vitest";
import filledText from "./filledText.ts";

it("replaces every placeholder in a text with its value", () => {
  // Exercise
  const text = filledText("{price} now, back within {days} days, {price}.", {
    price: "100 ₪",
    days: "30",
  });

  // Verify
  expect(text).toBe("100 ₪ now, back within 30 days, 100 ₪.");
});

it("leaves a text without placeholders as it is", () => {
  // Exercise
  const text = filledText("Nothing to fill.", { price: "100 ₪" });

  // Verify
  expect(text).toBe("Nothing to fill.");
});

it("refuses a text that names a placeholder without a value", () => {
  // Exercise and verify
  expect(() => filledText("Only {slots} left.", { price: "100 ₪" })).toThrow(
    "{slots}",
  );
});
