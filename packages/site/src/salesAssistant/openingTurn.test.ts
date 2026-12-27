import { expect, it } from "vitest";
import openingTurn from "./openingTurn.ts";
import type SalesAssistantContent from "./SalesAssistantContent.ts";

it("opens by saying that it is automated and asking who the visitor is", () => {
  // Setup SUT
  const content: SalesAssistantContent = {
    launcherLabel: "Open",
    title: "Questions",
    closeLabel: "Close",
    automatedNotice: "Automated.",
    assistantName: "Assistant",
    visitorName: "You",
    messageLabel: "Message",
    messagePlaceholder: "Ask",
    sendLabel: "Send",
    quickRepliesLabel: "Quick replies",
    greeting: "I am automated.",
    personaQuestion: "Who is it for?",
    personas: {
      child: {
        label: "My parents",
        phrases: ["אמא שלי"],
        reply: "For a parent.",
      },
      parent: { label: "Myself", phrases: ["לעצמי"], reply: "For yourself." },
      other: { label: "Other", phrases: ["מישהו אחר"], reply: "For another." },
    },
    computerQuestions: {
      child: "Which computer do they use?",
      parent: "Which computer do you use?",
      other: "Which computer?",
    },
    computers: {
      mac: {
        label: "Mac",
        summary: "Mac",
        phrases: ["מק"],
        reply: "Runs on a Mac.",
      },
      windows: {
        label: "Windows",
        summary: "Windows",
        phrases: ["ווינדוס"],
        reply: "Not on Windows yet.",
      },
      linux: {
        label: "Linux",
        summary: "Linux",
        phrases: ["לינוקס"],
        reply: "Runs on Linux.",
      },
      unknown: {
        label: "Not sure",
        summary: "Unknown",
        phrases: ["לא יודעת איזה"],
        reply: "We will find out.",
      },
    },
    topicsPrompt: "What else?",
    topics: [
      {
        id: "price",
        label: "Price?",
        summary: "price",
        phrases: ["מחיר", "כמה זה עולה"],
        answer: "It costs 100.",
      },
      {
        id: "difficulty",
        label: "Too hard?",
        summary: "difficulty",
        phrases: ["מסובך"],
        answer: "They will manage.",
        answerForParent: "You will manage.",
      },
    ],
    human: { label: "A person", phrases: ["נציג"], reply: "Here is a person." },
    noMatch: "I have no answer to that.",
    links: {
      whatsApp: "WhatsApp",
      email: "Email",
      windowsWaitingList: "Waiting list",
    },
    emailSubject: "Question",
    handoffMessage: {
      opening: "Hello.",
      personas: {
        child: "For my parents.",
        parent: "For me.",
        other: "For another.",
      },
      computerPrefix: "Computer:",
      topicsPrefix: "Asked about:",
      unansweredPrefix: "Open question:",
    },
  };

  // Exercise
  const turn = openingTurn(content);

  // Verify
  expect(turn).toEqual({
    state: {
      persona: null,
      computer: null,
      topicIds: [],
      unansweredMessage: null,
    },
    texts: ["I am automated.", "Who is it for?"],
    quickReplies: [
      { id: "persona:child", label: "My parents" },
      { id: "persona:parent", label: "Myself" },
      { id: "persona:other", label: "Other" },
    ],
    links: [],
  });
});
