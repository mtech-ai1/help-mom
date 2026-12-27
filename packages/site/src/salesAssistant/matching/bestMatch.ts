import phraseLengthIfSaid from "./phraseLengthIfSaid.ts";

/**
 * Of the candidates, each with the phrases that give it away, the one the
 * visitor's normalized words most surely mean, or undefined when they say none
 * of the phrases. The longest phrase said wins; between two as long, the
 * candidate with more phrases said; then the first.
 */
export default function bestMatch<Candidate extends { phrases: string[] }>(
  visitorWords: string[],
  candidates: Candidate[],
): Candidate | undefined {
  let bestCandidate: Candidate | undefined;
  let bestLongestPhrase = 0;
  let bestPhraseCount = 0;
  for (const candidate of candidates) {
    const saidPhraseLengths = candidate.phrases
      .map((phrase) => phraseLengthIfSaid(visitorWords, phrase))
      .filter((phraseLength) => phraseLength > 0);
    const longestPhrase = Math.max(0, ...saidPhraseLengths);
    if (
      longestPhrase > bestLongestPhrase ||
      (longestPhrase === bestLongestPhrase &&
        saidPhraseLengths.length > bestPhraseCount)
    ) {
      bestCandidate = candidate;
      bestLongestPhrase = longestPhrase;
      bestPhraseCount = saidPhraseLengths.length;
    }
  }
  return bestCandidate;
}
