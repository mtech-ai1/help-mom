// The suggestion of the visitor's language on the English home page. The text
// the visitor sees lives in the page, never here.

const DISMISSED_SUGGESTION_KEY = "cyrano-language-suggestion-dismissed";
// The codes that some browsers still send for a language, with the one the
// site names it by: `iw` is Hebrew's old code.
const LANGUAGE_CODE_ALIASES = { iw: "he" };

function browserTimeZone() {
  try {
    return Intl.DateTimeFormat().resolvedOptions().timeZone;
  } catch {
    // No time zone to tell: no suggestion comes from it.
    return undefined;
  }
}

// The suggestion that the page marks for the visitor's time zone, which wins
// over the browser's languages: a visitor in that country is offered its
// language even where their browser asks for English first.
function timeZoneSuggestion(languageSuggestions) {
  const timeZone = browserTimeZone();
  return languageSuggestions.find((suggestion) =>
    (suggestion.dataset.suggestTimeZones || "").split(" ").includes(timeZone),
  );
}

function suggestedLanguage(availableLanguages) {
  for (const preferredLanguage of navigator.languages || [navigator.language]) {
    const languageCode = (preferredLanguage || "").toLowerCase().split("-")[0];
    const primaryLanguage = LANGUAGE_CODE_ALIASES[languageCode] ?? languageCode;
    if (primaryLanguage === "en") {
      return null;
    }
    if (availableLanguages.includes(primaryLanguage)) {
      return primaryLanguage;
    }
  }
  return null;
}

function readDismissal() {
  try {
    return localStorage.getItem(DISMISSED_SUGGESTION_KEY) === "true";
  } catch {
    // Storage is blocked, as in some private windows: the suggestion just shows again.
    return false;
  }
}

function storeDismissal() {
  try {
    localStorage.setItem(DISMISSED_SUGGESTION_KEY, "true");
  } catch {
    // Storage is blocked: nothing to remember.
  }
}

function setUpLanguageSuggestions(languageSuggestions) {
  if (readDismissal()) {
    return;
  }
  const availableLanguages = languageSuggestions.map(
    (suggestion) => suggestion.dataset.suggestLanguage,
  );
  const language = suggestedLanguage(availableLanguages);
  const languageSuggestion =
    timeZoneSuggestion(languageSuggestions) ??
    languageSuggestions.find(
      (suggestion) => suggestion.dataset.suggestLanguage === language,
    );
  if (!languageSuggestion) {
    return;
  }
  languageSuggestion.hidden = false;
  languageSuggestion.querySelector("button").addEventListener("click", () => {
    languageSuggestion.hidden = true;
    storeDismissal();
  });
}

setUpLanguageSuggestions([
  ...document.querySelectorAll("[data-suggest-language]"),
]);
