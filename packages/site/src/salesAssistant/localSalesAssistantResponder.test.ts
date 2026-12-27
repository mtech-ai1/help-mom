import { expect, it } from "vitest";
import localSalesAssistantResponder from "./localSalesAssistantResponder.ts";
import type SalesAssistantSetup from "./SalesAssistantSetup.ts";

it("answers a visitor's message from the knowledge base, with no server", async () => {
  // Setup SUT
  const setup: SalesAssistantSetup = {
    content: {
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
        other: {
          label: "Other",
          phrases: ["מישהו אחר"],
          reply: "For another.",
        },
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
      human: {
        label: "A person",
        phrases: ["נציג"],
        reply: "Here is a person.",
      },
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
    },
    whatsAppNumber: "972500000000",
    email: "hello@example.com",
    windowsWaitingListUrl: "#windows",
  };
  const respond = localSalesAssistantResponder(setup);

  // Exercise
  const turn = await respond(
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "מה המחיר?" },
  );

  // Verify
  expect(turn.texts).toEqual(["It costs 100.", "What else?"]);
});
