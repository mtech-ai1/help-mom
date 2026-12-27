import { expect, it } from "vitest";
import bestMatch from "./bestMatch.ts";
import normalizedWords from "./normalizedWords.ts";

it("picks the candidate whose phrase the visitor says", () => {
  // Exercise
  const match = bestMatch(normalizedWords("מה המחיר?"), [
    { id: "privacy", phrases: ["פרטיות"] },
    { id: "price", phrases: ["מחיר", "עולה"] },
  ]);

  // Verify
  expect(match?.id).toBe("price");
});

it("prefers the candidate with the longer phrase said", () => {
  // Exercise
  const match = bestMatch(normalizedWords("כמה זמן לוקחת ההתקנה?"), [
    { id: "price", phrases: ["כמה"] },
    { id: "installation", phrases: ["כמה זמן"] },
  ]);

  // Verify
  expect(match?.id).toBe("installation");
});

it("prefers, between phrases as long, the candidate with more of its phrases said", () => {
  // Exercise
  const match = bestMatch(normalizedWords("ההתקנה מסובכת?"), [
    { id: "difficulty", phrases: ["מסובך", "מסובכת"] },
    { id: "installation", phrases: ["התקנה", "מסובכת", "להתקין"] },
  ]);

  // Verify
  expect(match?.id).toBe("installation");
});

it("picks the first of two candidates that match as well", () => {
  // Exercise
  const match = bestMatch(normalizedWords("מחיר"), [
    { id: "first", phrases: ["מחיר"] },
    { id: "second", phrases: ["מחיר"] },
  ]);

  // Verify
  expect(match?.id).toBe("first");
});

it("picks no candidate when the visitor says none of the phrases", () => {
  // Exercise
  const match = bestMatch(normalizedWords("בלה בלה בלה"), [
    { id: "price", phrases: ["מחיר"] },
  ]);

  // Verify
  expect(match).toBeUndefined();
});
