import type ConversationState from "./ConversationState.ts";

/** A reply that the visitor picks in place of typing. */
interface QuickReply {
  id: string;
  label: string;
}

/** A link under the assistant's messages: where a person, or a form, takes over. */
interface AssistantLink {
  kind: "whatsApp" | "email" | "windowsWaitingList";
  label: string;
  url: string;
}

/**
 * The assistant's turn: the state after the visitor's message, the messages it
 * says, the quick replies it offers next and the links it shows.
 */
interface AssistantTurn {
  state: ConversationState;
  texts: string[];
  quickReplies: QuickReply[];
  links: AssistantLink[];
}

export default AssistantTurn;
