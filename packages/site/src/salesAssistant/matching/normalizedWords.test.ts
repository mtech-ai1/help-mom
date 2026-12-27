import { expect, it } from "vitest";
import normalizedWords from "./normalizedWords.ts";

it("splits a sentence into its words, without its punctuation", () => {
  // Exercise
  const words = normalizedWords("כמה זה עולה? תודה!");

  // Verify
  expect(words).toEqual(["כמה", "זה", "עולה", "תודה"]);
});

it("writes each final letter as its ordinary form", () => {
  // Exercise
  const words = normalizedWords("מחשבים חלון מסך כסף קפיץ");

  // Verify
  expect(words).toEqual(["מחשבימ", "חלונ", "מסכ", "כספ", "קפיצ"]);
});

it("drops the vowel points of pointed Hebrew", () => {
  // Exercise
  const words = normalizedWords("שָׁלוֹם");

  // Verify
  expect(words).toEqual(["שלומ"]);
});

it("puts Latin letters in lower case", () => {
  // Exercise
  const words = normalizedWords("Windows או MacBook");

  // Verify
  expect(words).toEqual(["windows", "או", "macbook"]);
});

it("parts a Hebrew prefix from the Latin word it is hyphenated to", () => {
  // Exercise
  const words = normalizedWords("ב-Windows");

  // Verify
  expect(words).toEqual(["ב", "windows"]);
});

it("keeps an abbreviation written with a quotation mark as one word", () => {
  // Exercise
  const words = normalizedWords('כולל מע"מ וש״ח');

  // Verify
  expect(words).toEqual(["כולל", "מעמ", "ושח"]);
});

it("finds no words in a text of punctuation only", () => {
  // Exercise
  const words = normalizedWords("?!... ");

  // Verify
  expect(words).toEqual([]);
});
