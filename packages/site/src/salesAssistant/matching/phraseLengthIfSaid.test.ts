import { expect, it } from "vitest";
import normalizedWords from "./normalizedWords.ts";
import phraseLengthIfSaid from "./phraseLengthIfSaid.ts";

it("counts the words of a phrase that the visitor says in order", () => {
  // Exercise
  const phraseLength = phraseLengthIfSaid(
    normalizedWords("רציתי לדעת כמה זה עולה בבקשה"),
    "כמה זה עולה",
  );

  // Verify
  expect(phraseLength).toBe(3);
});

it("finds a phrase whose words the visitor says behind prefix letters", () => {
  // Exercise
  const phraseLength = phraseLengthIfSaid(
    normalizedWords("ומה לגבי ההחזר הכספי?"),
    "החזר כספי",
  );

  // Verify
  expect(phraseLength).toBe(2);
});

it("finds a phrase written with final letters in words the visitor writes without them", () => {
  // Exercise
  const phraseLength = phraseLengthIfSaid(
    normalizedWords("איזה מחשבימ"),
    "מחשבים",
  );

  // Verify
  expect(phraseLength).toBe(1);
});

it("finds no phrase whose words the visitor says apart from each other", () => {
  // Exercise
  const phraseLength = phraseLengthIfSaid(
    normalizedWords("כמה אנשים חושבים שזה עולה"),
    "כמה זה עולה",
  );

  // Verify
  expect(phraseLength).toBe(0);
});

it("finds no phrase in a message without words", () => {
  // Exercise
  const phraseLength = phraseLengthIfSaid(normalizedWords("???"), "מחיר");

  // Verify
  expect(phraseLength).toBe(0);
});

it("finds no phrase that has no words itself", () => {
  // Exercise
  const phraseLength = phraseLengthIfSaid(normalizedWords("מחיר"), "?");

  // Verify
  expect(phraseLength).toBe(0);
});
