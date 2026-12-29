import { expect, it } from "vitest";
import handoffMessage from "./handoffMessage.ts";

it("sums up who the visitor is, their computer and the topics they asked about, one line each", () => {
  // Exercise
  const message = handoffMessage(
    {
      persona: "child",
      computer: "mac",
      topicIds: ["price", "privacy"],
      unansweredMessage: null,
    },
    {
      handoffMessage: {
        opening: "היי, הגעתי מהאתר.",
        personas: { child: "להורים שלי.", parent: "לעצמי.", other: "לאחר." },
        computerPrefix: "המחשב:",
        topicsPrefix: "שאלתי על:",
        unansweredPrefix: "נשאר פתוח:",
      },
      computers: {
        mac: { label: "Mac", summary: "Mac", phrases: ["mac"], reply: "" },
        windows: { label: "W", summary: "Windows", phrases: ["w"], reply: "" },
        linux: { label: "L", summary: "Linux", phrases: ["l"], reply: "" },
        unknown: { label: "?", summary: "לא ידוע", phrases: ["?"], reply: "" },
      },
      topics: [
        { id: "price", label: "", summary: "מחיר", phrases: ["a"], answer: "" },
        {
          id: "privacy",
          label: "",
          summary: "פרטיות",
          phrases: ["b"],
          answer: "",
        },
      ],
    },
  );

  // Verify
  expect(message).toBe(
    "היי, הגעתי מהאתר.\nלהורים שלי.\nהמחשב: Mac\nשאלתי על: מחיר, פרטיות",
  );
});

it("says only the opening when the assistant has learnt nothing yet", () => {
  // Exercise
  const message = handoffMessage(
    { persona: null, computer: null, topicIds: [], unansweredMessage: null },
    {
      handoffMessage: {
        opening: "היי, הגעתי מהאתר.",
        personas: { child: "א", parent: "ב", other: "ג" },
        computerPrefix: "המחשב:",
        topicsPrefix: "שאלתי על:",
        unansweredPrefix: "נשאר פתוח:",
      },
      computers: {
        mac: { label: "Mac", summary: "Mac", phrases: ["mac"], reply: "" },
        windows: { label: "W", summary: "Windows", phrases: ["w"], reply: "" },
        linux: { label: "L", summary: "Linux", phrases: ["l"], reply: "" },
        unknown: { label: "?", summary: "לא ידוע", phrases: ["?"], reply: "" },
      },
      topics: [],
    },
  );

  // Verify
  expect(message).toBe("היי, הגעתי מהאתר.");
});

it("quotes the visitor's message that the assistant had no answer to", () => {
  // Exercise
  const message = handoffMessage(
    {
      persona: "parent",
      computer: null,
      topicIds: [],
      unansweredMessage: "יש הנחה לוותיקים?",
    },
    {
      handoffMessage: {
        opening: "היי.",
        personas: { child: "א", parent: "לעצמי.", other: "ג" },
        computerPrefix: "המחשב:",
        topicsPrefix: "שאלתי על:",
        unansweredPrefix: "נשאר פתוח:",
      },
      computers: {
        mac: { label: "Mac", summary: "Mac", phrases: ["mac"], reply: "" },
        windows: { label: "W", summary: "Windows", phrases: ["w"], reply: "" },
        linux: { label: "L", summary: "Linux", phrases: ["l"], reply: "" },
        unknown: { label: "?", summary: "לא ידוע", phrases: ["?"], reply: "" },
      },
      topics: [],
    },
  );

  // Verify
  expect(message).toBe("היי.\nלעצמי.\nנשאר פתוח: יש הנחה לוותיקים?");
});

it("cuts a very long unanswered message to 200 characters", () => {
  // Exercise
  const message = handoffMessage(
    {
      persona: null,
      computer: null,
      topicIds: [],
      unansweredMessage: "א".repeat(500),
    },
    {
      handoffMessage: {
        opening: "היי.",
        personas: { child: "א", parent: "ב", other: "ג" },
        computerPrefix: "המחשב:",
        topicsPrefix: "שאלתי על:",
        unansweredPrefix: "פתוח:",
      },
      computers: {
        mac: { label: "Mac", summary: "Mac", phrases: ["mac"], reply: "" },
        windows: { label: "W", summary: "Windows", phrases: ["w"], reply: "" },
        linux: { label: "L", summary: "Linux", phrases: ["l"], reply: "" },
        unknown: { label: "?", summary: "לא ידוע", phrases: ["?"], reply: "" },
      },
      topics: [],
    },
  );

  // Verify
  expect(message).toBe(`היי.\nפתוח: ${"א".repeat(200)}`);
});
