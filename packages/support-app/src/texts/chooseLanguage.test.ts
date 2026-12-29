import { expect, it } from "vitest";
import chooseLanguage from "./chooseLanguage.ts";

it.each([
  { browserLanguages: ["it-IT", "en-US"], language: "it" },
  { browserLanguages: ["nl-NL", "lt"], language: "lt" },
  { browserLanguages: ["EN-gb"], language: "en" },
  { browserLanguages: ["he-IL", "en-US"], language: "he" },
  { browserLanguages: ["he"], language: "he" },
])(
  "speaks the first of the browser's languages it knows, of $browserLanguages",
  ({ browserLanguages, language }) => {
    // Exercise and verify
    expect(chooseLanguage(browserLanguages)).toBe(language);
  },
);

it("speaks English when it knows none of the browser's languages", () => {
  // Exercise and verify
  expect(chooseLanguage(["nl-NL", "sv"])).toBe("en");
});

it.each([
  { browserLanguages: ["iw"] },
  { browserLanguages: ["iw-IL", "en-US"] },
  { browserLanguages: ["IW-il"] },
])(
  "speaks Hebrew to a browser that names it by its old code, in $browserLanguages",
  ({ browserLanguages }) => {
    // Exercise and verify
    expect(chooseLanguage(browserLanguages)).toBe("he");
  },
);
