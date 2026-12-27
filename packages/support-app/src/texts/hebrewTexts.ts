import type Texts from "./Texts.ts";

/**
 * A one-letter Hebrew word joined to `name` as Hebrew writes it: attached to a
 * name in Hebrew letters, "לרוזה", and with a hyphen before a name in another
 * script, "ל-Rosa".
 */
function prefixed(prefix: "ל" | "מ", name: string): string {
  return /^[א-ת]/u.test(name) ? `${prefix}${name}` : `${prefix}-${name}`;
}

/**
 * The support app in Hebrew, written from right to left. Hebrew marks gender in
 * the second person and in the present tense, and neither the helper's nor the
 * user's gender is known: so it addresses the helper in the plural, which says
 * both, names buttons by their action, and never makes the user the subject of
 * a verb. What the user does on their computer is told in the impersonal
 * plural, "on the other side they open…". Cyrano and the key's prefix stay in
 * Latin letters.
 */
export default {
  language: "he",
  common: {
    back: "חזרה",
    next: "הבא",
    offline: "אין כרגע חיבור לשרת של Cyrano: ננסה שוב בעוד רגע.",
  },
  key: {
    welcomeTitle: "עזרה מרחוק למשתמשי Cyrano",
    haveCode: "יש לי קוד",
    haveKey: "כבר יש לי מפתח",
    savedNamesTitle: "למי תרצו לעזור?",
    addSomeone: "הוספת אדם חדש",
    codeTitle: "הזינו את הקוד",
    codeLabel: "הקוד",
    whereIsCodeTitle: "איפה הקוד?",
    whereIsCodeInstructions: [
      ["בצד השני פותחים את ההגדרות של Cyrano, בעמוד ", "תמיכה מרחוק"],
      ["בוחרים ", "הוספת עוזר", ", כותבים את השם שלכם, ואז ", "יצירת קוד"],
      ["מקריאים לכם את תשע הספרות. הקוד תקף ל-10 דקות."],
    ],
    receivingKey: "מקבלים את המפתח…",
    unknownCode:
      "הקוד הזה לא מוצג כרגע אצל אף אחד. בדקו שהקלדתם אותו נכון; אם עברו 10 דקות, בקשו קוד חדש.",
    wrongCode: "הקוד שגוי. בקשו מהצד השני ליצור קוד חדש, והזינו אותו כאן.",
    interrupted: "קבלת המפתח נקטעה. בקשו קוד חדש ונסו שוב.",
    saveKeyTitle: "שמרו את המפתח",
    saveKeyLead:
      "עם המפתח הזה תוכלו לעזור לאדם הזה מכל מחשב או טלפון. אם המפתח יאבד, יהיה צריך להוסיף אתכם מחדש.",
    openWhenAsked:
      "כשיבקשו מכם עזרה, בטלפון או פנים אל פנים, פתחו את העמוד הזה.",
    key: "מפתח",
    saveToPasswordManager: "שמירה במנהל הסיסמאות",
    checkSaved:
      "ודאו שמנהל הסיסמאות שמר את המפתח. אם הוא לא הציע לשמור, העתיקו את המפתח ושמרו אותו בעצמכם, עם השם שמופיע למעלה.",
    copyKey: "העתקת המפתח",
    keyCopied: "המפתח הועתק",
    unlockTitle: (name) =>
      name === null ? "פתחו עם המפתח שלכם" : `עזרה ${prefixed("ל", name)}`,
    userName: "למי עוזרים",
    unlock: "פתיחה",
    // The left-to-right mark keeps the underscore with the Latin letters
    // before it: alone before the full stop, it would follow the Hebrew
    // around it, and show on the wrong side of "CyranoKey".
    invalidKey:
      "זה לא מפתח של Cyrano. ודאו שהעתקתם את כולו: הוא מתחיל ב-CyranoKey_\u200E.",
    removeFromList: "הסרה מהרשימה",
    removalQuestion: (name) => `להסיר את ${name} מהרשימה?`,
    removalExplanation: (name) =>
      `הדפדפן הזה ישכח את השם ואת התמונה של ${name}. המפתח נשאר במנהל הסיסמאות שלכם: כדי לעזור שוב ${prefixed("ל", name)}, בחרו ״כבר יש לי מפתח״.`,
    cancelRemoval: "ביטול",
    remove: "הסרה",
  },
  room: {
    helping: (name) => `עוזרים ${prefixed("ל", name)}`,
    waitingTitle: (name) => `עזרה ${prefixed("ל", name)}`,
    waitingText: (name) =>
      `כשמגיעה בקשת עזרה ${prefixed("מ", name)}, התקשרו מכאן: המחשב של ${name} יצלצל, ואם יענו לכם, תראו את המסך ותוכלו לדבר.`,
    connected: "מחוברים",
    connecting: "מתחברים…",
    helpAnother: "עזרה לאדם אחר",
    microphoneDenied:
      "הדפדפן לא מאפשר ל-Cyrano להשתמש במיקרופון: אשרו את הגישה בהגדרות האתר, ואז התקשרו שוב.",
    callWithoutMicrophone: "התקשרו בלי מיקרופון",
    call: (name) => `התקשרו אל ${name}`,
    callingTitle: (name) => `מתקשרים אל ${name}`,
    callingText: () => "כשיענו לכם, תראו את המסך ותוכלו לדבר.",
    reachingComputer: (name) => `מתקשרים למחשב של ${name}…`,
    ringingComputer: (name) => `המחשב של ${name} מצלצל`,
    hangUp: "ביטול",
  },
  remoteSupportSession: {
    connecting: (name) => `מתחברים למסך של ${name}…`,
    screenOf: (name) => `המסך של ${name}`,
    pointHintMouse: (name) =>
      `לחצו על נקודה, או גררו על פני אזור, כדי לסמן אותם על המסך של ${name}`,
    pointHintTouch: (name) =>
      `לחצו לחיצה ארוכה על נקודה כדי לסמן אותה על המסך של ${name}, או לחצו לחיצה ארוכה וגררו על פני אזור; הקישו פעמיים כדי להגדיל`,
    remoteSupportSessionWith: (name) => `תמיכה מרחוק עם ${name}`,
    tools: "כלים",
    moveTools: "גררו כדי להזיז את הכלים",
    clearPointer: "הסרת המסגרת",
    microphone: "מיקרופון",
    turnOffMicrophone: "כיבוי המיקרופון",
    turnOnMicrophone: "הפעלת המיקרופון",
    noMicrophone: "התקשרתם בלי מיקרופון",
    end: "סיום התמיכה מרחוק",
    speaking: (name) => `שומעים את ${name}`,
    userMicrophoneOff: (name) => `המיקרופון של ${name} כבוי`,
    inRemoteSupportSession: (duration) => `בתמיכה מרחוק · ${duration}`,
    gestureHints: [
      { gesture: "הקשה כפולה:", effect: "הגדלה או הקטנה" },
      { gesture: "שתי אצבעות:", effect: "פישוק להגדלה, ואז הזזה" },
      { gesture: "לחיצה ארוכה:", effect: "סימון נקודה" },
      { gesture: "לחיצה ארוכה וגרירה:", effect: "סימון אזור" },
    ],
    closeGestureHints: "סגירת הטיפים",
    showWholeScreen: "הצגת המסך כולו",
    notStartedTitle: "התמיכה מרחוק לא התחילה",
    notStartedText: (name) =>
      `החיבור אל Cyrano נותק לפני שהתמיכה מרחוק התחילה. חזרו והתקשרו שוב אל ${name}.`,
    endedTitle: "התמיכה מרחוק הסתיימה",
    endedByUser: (name) => `התמיכה מרחוק הסתיימה מהצד של ${name}.`,
    endedByYou: "סיימתם את התמיכה מרחוק.",
    notConnectedTitle: "אי אפשר להתחבר",
    notConnectedText: (name) =>
      `החיבור למחשב של ${name} לא הצליח: ייתכן שאחת משתי הרשתות חוסמת תמיכה מרחוק. נסו מרשת אחרת, למשל מהגלישה הסלולרית בטלפון, והתקשרו שוב אל ${name}.`,
    connectionLostTitle: "החיבור נותק",
    connectionLostText: (name) =>
      `החיבור למחשב של ${name} נותק במהלך התמיכה מרחוק. אם עדיין צריך עזרה, התקשרו שוב אל ${name}.`,
    helperCallDeclinedTitle: (name) => `אי אפשר לדבר עם ${name} כרגע`,
    helperCallDeclinedText: () => "השיחה נדחתה. אפשר לנסות שוב מאוחר יותר.",
    helperCallNotAnsweredTitle: (name) => `אין מענה ${prefixed("מ", name)}`,
    helperCallNotAnsweredText: () =>
      "המחשב צלצל במשך דקה. נסו שוב מאוחר יותר: השיחה שלא נענתה תישאר רשומה במחשב.",
    helperCallUnreachableTitle: (name) => `המחשב של ${name} לא מגיב`,
    helperCallUnreachableText:
      "ייתכן שהוא כבוי, או ש-Cyrano לא פתוח. נסו שוב מאוחר יותר.",
    helperCallBusyTitle: (name) => `${name} באמצע שימוש ב-Cyrano כרגע`,
    helperCallBusyText: "נסו שוב בעוד רגע.",
  },
} satisfies Texts;
