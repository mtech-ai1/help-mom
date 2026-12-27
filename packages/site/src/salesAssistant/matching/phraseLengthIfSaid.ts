import matchesKeyword from "./matchesKeyword.ts";
import normalizedWords from "./normalizedWords.ts";

/**
 * How many words the phrase has, if the visitor's normalized words say it: its
 * words one after the other, each as `matchesKeyword` finds it. Zero if they do
 * not, or if the phrase has no words. A longer phrase is a surer sign of what
 * the visitor means.
 */
export default function phraseLengthIfSaid(
  visitorWords: string[],
  phrase: string,
): number {
  const phraseWords = normalizedWords(phrase);
  if (phraseWords.length === 0) {
    return 0;
  }
  const isSaid = visitorWords.some((_, startIndex) =>
    phraseWords.every((phraseWord, phraseWordIndex) => {
      const visitorWord = visitorWords[startIndex + phraseWordIndex];
      return (
        visitorWord !== undefined && matchesKeyword(visitorWord, phraseWord)
      );
    }),
  );
  return isSaid ? phraseWords.length : 0;
}
