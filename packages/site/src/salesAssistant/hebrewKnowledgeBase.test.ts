// The Hebrew knowledge base itself, `src/content/salesAssistant/he.toml`, read
// as the site reads it: whether its phrases catch what visitors really type.
import { readFile } from "node:fs/promises";
import { parse } from "smol-toml";
import { expect, it } from "vitest";
import salesAssistantSchema from "./salesAssistantSchema.ts";
import understoodMessage from "./understoodMessage.ts";

/** A generic reader: it supplies no test data, only the content under test. */
async function readHebrewKnowledgeBase() {
  const toml = await readFile(
    new URL("../content/salesAssistant/he.toml", import.meta.url),
    "utf8",
  );
  return salesAssistantSchema.parse(parse(toml));
}

it.each([
  ["מה זה בכלל?", "what"],
  ["איך זה עובד", "how"],
  ["כמה זה עולה?", "price"],
  ["מה המחיר", "price"],
  ["זה בחינם או שיש תשלום?", "price"],
  ["מה עם הפרטיות של אמא", "privacy"],
  ["מי רואה את המסך שלה?", "privacy"],
  ["הוא מקליט אותה כל הזמן?", "privacy"],
  ["זה עוזר נגד הונאות?", "scams"],
  ["היא קיבלה מייל חשוד מהבנק", "scams"],
  ["על אילו מחשבים זה עובד", "computers"],
  ["זה עובד גם באייפד?", "computers"],
  ["איך מתקינים את זה", "installation"],
  ["כמה זמן לוקחת ההתקנה", "installation"],
  ["יש אחריות?", "guarantee"],
  ["ואם נתחרט אפשר לקבל החזר כספי?", "guarantee"],
  ["אבא שלי לא יסתדר עם זה", "wont-manage"],
  ["היא מבוגרת ולא טכנולוגית", "wont-manage"],
  ["הוא לוחץ במקום המשתמש?", "control"],
  ["אפשר לעזור לה מרחוק?", "helper"],
  ["זה בעברית?", "hebrew"],
])("takes %s as a question about the topic %s", async (text, topicId) => {
  // Setup SUT
  const content = await readHebrewKnowledgeBase();

  // Exercise
  const understood = understoodMessage(
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text },
    content,
  );

  // Verify
  expect(understood.topic?.id).toBe(topicId);
});

it.each([
  ["יש לה ווינדוס", "windows"],
  ["מחשב של מיקרוסופט, חלונות 11", "windows"],
  ["Windows", "windows"],
  ["יש לו מקבוק", "mac"],
  ["מחשב של אפל", "mac"],
  ["הוא על לינוקס", "linux"],
  ["אני לא יודעת איזה מחשב זה", "unknown"],
])("takes %s as the computer %s", async (text, computer) => {
  // Setup SUT
  const content = await readHebrewKnowledgeBase();

  // Exercise
  const understood = understoodMessage(
    { persona: "child", computer: null, topicIds: [], unansweredMessage: null },
    { text },
    content,
  );

  // Verify
  expect(understood.computer).toBe(computer);
});

it.each([
  ["זה בשביל אמא שלי", "child"],
  ["להורים שלי", "child"],
  ["בשביל סבתא", "child"],
  ["זה לעצמי", "parent"],
  ["בשביל המחשב שלי", "parent"],
  ["לשכנה שלי", "other"],
])("takes %s as the persona %s", async (text, persona) => {
  // Setup SUT
  const content = await readHebrewKnowledgeBase();

  // Exercise
  const understood = understoodMessage(
    { persona: null, computer: null, topicIds: [], unansweredMessage: null },
    { text },
    content,
  );

  // Verify
  expect(understood.persona).toBe(persona);
});

it.each([
  "אפשר לדבר עם נציג?",
  "אני רוצה לדבר עם בן אדם",
  "מה הוואטסאפ שלכם",
  "איך אפשר להזמין",
])("takes %s as a request for a person", async (text) => {
  // Setup SUT
  const content = await readHebrewKnowledgeBase();

  // Exercise
  const understood = understoodMessage(
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text },
    content,
  );

  // Verify
  expect(understood.wantsHuman).toBe(true);
});

it.each([
  "מה מזג האוויר מחר בחיפה",
  "asdf qwer zxcv",
  "תכתוב לי שיר על חתולים",
  "שלום",
])("finds nothing it knows in %s", async (text) => {
  // Setup SUT
  const content = await readHebrewKnowledgeBase();

  // Exercise
  const understood = understoodMessage(
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text },
    content,
  );

  // Verify
  expect(understood).toEqual({
    wantsHuman: false,
    persona: undefined,
    computer: undefined,
    topic: undefined,
  });
});
