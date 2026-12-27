/**
 * The letters that Hebrew joins to the start of a word: the, and, in, to, that,
 * from, as. Up to three of them come before one word, as in "ושב".
 */
const PREFIX_LETTERS = "הובלשמכ";
const LONGEST_PREFIX = 3;
/**
 * A keyword shorter than this is matched whole only: with a prefix taken off,
 * too many other words would be left looking like it.
 */
const SHORTEST_PREFIXED_KEYWORD = 2;

/**
 * Whether a normalized word of the visitor's is the normalized keyword, as it
 * is or behind Hebrew's prefix letters: "המחיר", "והמחיר" and "שבמחיר" are all
 * "מחיר".
 */
export default function matchesKeyword(word: string, keyword: string): boolean {
  if (word === keyword) {
    return true;
  }
  const prefixLength = word.length - keyword.length;
  return (
    keyword.length >= SHORTEST_PREFIXED_KEYWORD &&
    prefixLength >= 1 &&
    prefixLength <= LONGEST_PREFIX &&
    word.endsWith(keyword) &&
    Array.from(word.slice(0, prefixLength)).every((letter) =>
      PREFIX_LETTERS.includes(letter),
    )
  );
}
