import type Language from "./Language.ts";

/** The languages written from right to left; every other one is left to right. */
const RIGHT_TO_LEFT_LANGUAGES: Language[] = ["he"];

/**
 * The direction a language is written in, as the `dir` attribute names it. The
 * layout sets it on the page, and the stylesheets, written in logical
 * properties, follow it.
 */
export default function languageDirection(language: Language): "ltr" | "rtl" {
  return RIGHT_TO_LEFT_LANGUAGES.includes(language) ? "rtl" : "ltr";
}
