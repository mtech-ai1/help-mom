import type Language from "./texts/Language.ts";

/**
 * The way `language` is written across the page, as an HTML `dir`. The one
 * place that knows it: the document takes it as its `dir`, and the stylesheet
 * mirrors from there.
 */
export default function directionOf(language: Language): "ltr" | "rtl" {
  switch (language) {
    case "it":
    case "en":
    case "lt":
    case "es":
    case "fr":
    case "de":
    case "pt":
    case "pl":
      return "ltr";
    case "he":
      return "rtl";
  }
}
