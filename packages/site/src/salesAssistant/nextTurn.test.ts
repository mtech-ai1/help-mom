import { expect, it } from "vitest";
import nextTurn from "./nextTurn.ts";
import type SalesAssistantSetup from "./SalesAssistantSetup.ts";

it("records a visitor who picks the child's quick reply, and asks which computer their parents use", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    { persona: null, computer: null, topicIds: [], unansweredMessage: null },
    { text: "My parents", quickReplyId: "persona:child" },
  );

  // Verify
  expect(turn).toEqual({
    state: {
      persona: "child",
      computer: null,
      topicIds: [],
      unansweredMessage: null,
    },
    texts: ["For a parent.", "Which computer do they use?"],
    quickReplies: [
      { id: "computer:mac", label: "Mac" },
      { id: "computer:windows", label: "Windows" },
      { id: "computer:linux", label: "Linux" },
      { id: "computer:unknown", label: "Not sure" },
    ],
    links: [],
  });
});

it("tells a visitor on Windows that it does not run there yet, and offers the waiting list before a person", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    { persona: "child", computer: null, topicIds: [], unansweredMessage: null },
    { text: "Windows", quickReplyId: "computer:windows" },
  );

  // Verify
  expect(turn.state.computer).toBe("windows");
  expect(turn.texts[0]).toBe("Not on Windows yet.");
  expect(turn.links.map((link) => [link.kind, link.label])).toEqual([
    ["windowsWaitingList", "Waiting list"],
    ["whatsApp", "WhatsApp"],
    ["email", "Email"],
  ]);
  expect(turn.links[0]?.url).toBe("#windows");
});

it("understands Windows typed in Hebrew behind a prefix letter", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    { persona: "child", computer: null, topicIds: [], unansweredMessage: null },
    { text: "יש לה מחשב עם ווינדוס, אולי בווינדוס 11" },
  );

  // Verify
  expect(turn.state.computer).toBe("windows");
});

it("offers no links to a visitor whose computer the desktop app runs on", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    { persona: "child", computer: null, topicIds: [], unansweredMessage: null },
    { text: "Mac", quickReplyId: "computer:mac" },
  );

  // Verify
  expect(turn.texts).toEqual(["Runs on a Mac.", "What else?"]);
  expect(turn.links).toEqual([]);
});

it("answers a typed question about the price and remembers the topic", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "ומה המחיר?" },
  );

  // Verify
  expect(turn.texts).toEqual(["It costs 100.", "What else?"]);
  expect(turn.state.topicIds).toEqual(["price"]);
});

it("gives a parent the answer written for a parent", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "parent",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "זה לא מסובך?" },
  );

  // Verify
  expect(turn.texts[0]).toBe("You will manage.");
});

it("gives a child the general answer where a topic has another for a parent", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "זה לא מסובך?" },
  );

  // Verify
  expect(turn.texts[0]).toBe("They will manage.");
});

it("remembers a topic once however often the visitor asks about it", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "child",
      computer: "mac",
      topicIds: ["price"],
      unansweredMessage: null,
    },
    { text: "Price?", quickReplyId: "topic:price" },
  );

  // Verify
  expect(turn.state.topicIds).toEqual(["price"]);
});

it("offers next only the topics that the visitor has not asked about, and a person", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "Price?", quickReplyId: "topic:price" },
  );

  // Verify
  expect(turn.quickReplies).toEqual([
    { id: "topic:difficulty", label: "Too hard?" },
    { id: "human", label: "A person" },
  ]);
});

it("hands a visitor who asks for a person to WhatsApp, with a summary of the conversation", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "parent",
      computer: "linux",
      topicIds: ["price"],
      unansweredMessage: null,
    },
    { text: "אפשר נציג בבקשה?" },
  );

  // Verify
  expect(turn.texts).toEqual(["Here is a person."]);
  expect(turn.links[0]?.kind).toBe("whatsApp");
  expect(
    turn.links[0]?.url.startsWith("https://wa.me/972500000000?text="),
  ).toBe(true);
  expect(new URL(turn.links[0]?.url ?? "").searchParams.get("text")).toBe(
    "Hello.\nFor me.\nComputer: Linux\nAsked about: price",
  );
});

it("offers an email beside WhatsApp to a visitor who asks for a person", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "parent",
      computer: "linux",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "A person", quickReplyId: "human" },
  );

  // Verify
  expect(turn.links[1]).toEqual({
    kind: "email",
    label: "Email",
    url: "mailto:hello@example.com?subject=Question",
  });
});

it("says it has no answer to a message it does not understand, and offers a person", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "האם הירח עשוי מגבינה צהובה" },
  );

  // Verify
  expect(turn.texts).toEqual(["I have no answer to that."]);
  expect(turn.links.map((link) => link.kind)).toEqual(["whatsApp", "email"]);
});

it("puts the message it could not answer in the WhatsApp summary", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "יש הנחה לוותיקים?" },
  );

  // Verify
  expect(turn.state.unansweredMessage).toBe("יש הנחה לוותיקים?");
  expect(new URL(turn.links[0]?.url ?? "").searchParams.get("text")).toBe(
    "Hello.\nFor my parents.\nComputer: Mac\nOpen question: יש הנחה לוותיקים?",
  );
});

it("has no answer to an empty message", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    { persona: null, computer: null, topicIds: [], unansweredMessage: null },
    { text: "   " },
  );

  // Verify
  expect(turn.texts).toEqual(["I have no answer to that."]);
});

it("takes in who the visitor is, their computer and their question from one message", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    { persona: null, computer: null, topicIds: [], unansweredMessage: null },
    { text: "אמא שלי על ווינדוס, כמה זה עולה?" },
  );

  // Verify
  expect(turn.state).toEqual({
    persona: "child",
    computer: "windows",
    topicIds: ["price"],
    unansweredMessage: null,
  });
  expect(turn.texts).toEqual([
    "For a parent.",
    "Not on Windows yet.",
    "It costs 100.",
    "What else?",
  ]);
});

it("answers a question asked before the visitor said who they are, then asks it again", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    { persona: null, computer: null, topicIds: [], unansweredMessage: null },
    { text: "כמה זה עולה?" },
  );

  // Verify
  expect(turn.texts).toEqual(["It costs 100.", "Who is it for?"]);
  expect(turn.quickReplies.map((quickReply) => quickReply.id)).toEqual([
    "persona:child",
    "persona:parent",
    "persona:other",
  ]);
});

it("keeps who the visitor is when a later message mentions a mother", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "parent",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "אמא שלי שאלה על המחיר" },
  );

  // Verify
  expect(turn.state.persona).toBe("parent");
});

it("lets a visitor correct the computer later in the conversation", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "סליחה, בעצם זה לינוקס" },
  );

  // Verify
  expect(turn.state.computer).toBe("linux");
});

it("ignores a quick reply id that names nothing it knows", () => {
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

  // Exercise
  const turn = nextTurn(
    setup,
    {
      persona: "child",
      computer: "mac",
      topicIds: [],
      unansweredMessage: null,
    },
    { text: "?", quickReplyId: "topic:unicorns" },
  );

  // Verify
  expect(turn.texts).toEqual(["I have no answer to that."]);
});
