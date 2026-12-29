import { expect, it } from "vitest";
import filledContent from "./filledContent.ts";

it("fills the placeholders of the texts nested in objects and lists", () => {
  // Exercise
  const content = filledContent(
    { title: "{brand}", points: [{ text: "Costs {price}." }], count: 3 },
    { brand: "Guide", price: "100 ₪" },
  );

  // Verify
  expect(content).toEqual({
    title: "Guide",
    points: [{ text: "Costs 100 ₪." }],
    count: 3,
  });
});
