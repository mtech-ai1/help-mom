import { expect, it } from "vitest";
import matchesKeyword from "./matchesKeyword.ts";

it("matches a word that is the keyword itself", () => {
  // Exercise and verify
  expect(matchesKeyword("מחיר", "מחיר")).toBe(true);
});

it.each(["המחיר", "ומחיר", "במחיר", "למחיר", "שמחיר", "ממחיר", "כמחיר"])(
  "matches %s, the keyword behind one prefix letter",
  (word) => {
    // Exercise and verify
    expect(matchesKeyword(word, "מחיר")).toBe(true);
  },
);

it.each(["והמחיר", "שבמחיר", "ושהמחיר"])(
  "matches %s, the keyword behind several prefix letters",
  (word) => {
    // Exercise and verify
    expect(matchesKeyword(word, "מחיר")).toBe(true);
  },
);

it("does not match a word that only ends with the keyword, after letters that are no prefix", () => {
  // Exercise and verify
  expect(matchesKeyword("תמחיר", "מחיר")).toBe(false);
});

it("does not match a word with more prefix letters than Hebrew joins", () => {
  // Exercise and verify
  expect(matchesKeyword("ושכשהמחיר", "מחיר")).toBe(false);
});

it("does not match a word that only starts with the keyword", () => {
  // Exercise and verify
  expect(matchesKeyword("מחירון", "מחיר")).toBe(false);
});

it("matches a one-letter keyword only as a whole word", () => {
  // Exercise and verify
  expect(matchesKeyword("הא", "א")).toBe(false);
});
