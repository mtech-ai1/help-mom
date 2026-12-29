/** The letters that Hebrew writes differently at the end of a word. */
const FINAL_LETTERS: Record<string, string> = {
  ך: "כ",
  ם: "מ",
  ן: "נ",
  ף: "פ",
  ץ: "צ",
};

/**
 * The words of a text as the matching compares them: in lower case, without
 * Hebrew's vowel points and cantillation marks, without the geresh and the
 * quotation marks inside abbreviations, each final letter as its ordinary form,
 * and with no punctuation, which parts words as a space does. So "שָׁלוֹם,
 * Windows!" and "שלום windows" give the same words.
 */
export default function normalizedWords(text: string): string[] {
  return text
    .toLowerCase()
    .replaceAll(/[\u0591-\u05C7]/g, "")
    .replaceAll(/["'\u05F3\u05F4\u2019\u201D]/g, "")
    .replaceAll(/[ךםןףץ]/g, (finalLetter) => FINAL_LETTERS[finalLetter] ?? "")
    .split(/[^\p{L}\p{N}]+/u)
    .filter((word) => word !== "");
}
