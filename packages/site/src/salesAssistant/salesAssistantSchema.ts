import { z } from "astro/zod";

/** The phrases that give away what a visitor means, as `bestMatch` reads them. */
const phrases = z.array(z.string()).min(1);

/** Who the visitor is: its quick reply's label, and what the assistant answers. */
const persona = z.object({ label: z.string(), phrases, reply: z.string() });

/**
 * A computer the visitor may have: its quick reply's label, how the handoff
 * message names it, and what the assistant answers.
 */
const computer = z.object({
  label: z.string(),
  summary: z.string(),
  phrases,
  reply: z.string(),
});

/**
 * The sales assistant of the landing pages: every text it shows, and its
 * knowledge base. It answers by matching the visitor's words against the
 * phrases here, in the browser, with no server. Every field is plain text; a
 * text names a term of the offer by its placeholder, which `offerPlaceholders`
 * lists.
 */
export default z.object({
  /** The floating button that opens the panel. */
  launcherLabel: z.string(),
  /** The panel's title, and the name of the button that closes it. */
  title: z.string(),
  closeLabel: z.string(),
  /** Under the title, always in sight: that it is automated, not a person. */
  automatedNotice: z.string(),
  /** Before each message, for assistive technology: who says it. */
  assistantName: z.string(),
  visitorName: z.string(),
  /** The message field: its name, what it shows while empty, and its button. */
  messageLabel: z.string(),
  messagePlaceholder: z.string(),
  sendLabel: z.string(),
  /** Names the group of quick replies, for assistive technology. */
  quickRepliesLabel: z.string(),
  /** The assistant's first message, which says again that it is automated. */
  greeting: z.string(),
  personaQuestion: z.string(),
  personas: z.object({ child: persona, parent: persona, other: persona }),
  /** Which computer, asked of each persona in its own words. */
  computerQuestions: z.object({
    child: z.string(),
    parent: z.string(),
    other: z.string(),
  }),
  /**
   * The computers: the two the desktop app runs on, Windows, where it does not,
   * and a visitor who cannot tell.
   */
  computers: z.object({
    mac: computer,
    windows: computer,
    linux: computer,
    unknown: computer,
  }),
  /** Before the topics' quick replies, once the assistant knows the visitor. */
  topicsPrompt: z.string(),
  /**
   * The knowledge base: each topic's quick reply label, how the handoff message
   * names it, the phrases that give it away, and its answer, with another for a
   * parent where the answer speaks of their own computer.
   */
  topics: z
    .array(
      z.object({
        id: z.string().regex(/^[a-z]+(-[a-z]+)*$/),
        label: z.string(),
        summary: z.string(),
        phrases,
        answer: z.string(),
        answerForParent: z.string().optional(),
      }),
    )
    .min(1),
  /** A visitor who asks for a person: the quick reply, and the answer. */
  human: z.object({ label: z.string(), phrases, reply: z.string() }),
  /** When nothing matches: it says so, and offers a person. Never a guess. */
  noMatch: z.string(),
  /** The labels of the links under an answer. */
  links: z.object({
    whatsApp: z.string(),
    email: z.string(),
    windowsWaitingList: z.string(),
  }),
  /** The subject of the email that the email link opens. */
  emailSubject: z.string(),
  /**
   * The message that the WhatsApp link opens WhatsApp with, a summary of the
   * conversation, one line each: the opening, who the visitor is, and, each
   * after its prefix, the computer, the topics asked about and the last message
   * that the assistant had no answer to.
   */
  handoffMessage: z.object({
    opening: z.string(),
    personas: z.object({
      child: z.string(),
      parent: z.string(),
      other: z.string(),
    }),
    computerPrefix: z.string(),
    topicsPrefix: z.string(),
    unansweredPrefix: z.string(),
  }),
});
