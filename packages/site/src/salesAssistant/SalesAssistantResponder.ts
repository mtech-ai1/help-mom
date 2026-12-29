import type AssistantTurn from "./AssistantTurn.ts";
import type ConversationState from "./ConversationState.ts";
import type VisitorMessage from "./VisitorMessage.ts";

/**
 * The seam between the chat panel and whatever answers in it: the state of the
 * conversation and the visitor's message in, the assistant's turn out. The
 * panel knows nothing else of how an answer is found, so an endpoint backed by
 * a language model can take the place of `localSalesAssistantResponder` by
 * implementing this alone. It is asynchronous for that endpoint's sake.
 */
type SalesAssistantResponder = (
  state: ConversationState,
  visitorMessage: VisitorMessage,
) => Promise<AssistantTurn>;

export default SalesAssistantResponder;
