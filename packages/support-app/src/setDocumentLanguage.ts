import directionOf from "./directionOf.ts";
import type Language from "./texts/Language.ts";

/**
 * Tells the document which language the support app speaks, and which way it is
 * written: the stylesheet lays every page out from the document's `dir`.
 */
export default function setDocumentLanguage(language: Language): void {
  document.documentElement.lang = language;
  document.documentElement.dir = directionOf(language);
}
