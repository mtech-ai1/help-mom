import type Language from "./Language.ts";

const LANGUAGES: Language[] = [
  "it",
  "en",
  "lt",
  "es",
  "fr",
  "de",
  "pt",
  "pl",
  "he",
];

/**
 * The codes that browsers still give for a language under the name it had
 * before ISO 639 renamed it: "iw" is Hebrew.
 */
const LEGACY_CODES: { code: string; language: Language }[] = [
  { code: "iw", language: "he" },
];

/**
 * The first of the browser's languages that the support app speaks, or English,
 * which more of the others read than any other of its languages.
 */
export default function chooseLanguage(
  // `navigator.languages` is read-only.
  browserLanguages: readonly string[],
): Language {
  for (const browserLanguage of browserLanguages) {
    const primaryLanguage = browserLanguage.toLowerCase().split("-")[0];
    const language =
      LANGUAGES.find((spoken) => spoken === primaryLanguage) ??
      LEGACY_CODES.find((legacy) => legacy.code === primaryLanguage)?.language;
    if (language !== undefined) {
      return language;
    }
  }
  return "en";
}
