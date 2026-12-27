import type Computer from "./Computer.ts";
import type Persona from "./Persona.ts";

/**
 * What the sales assistant has learnt of the visitor so far, which the handoff
 * message sums up: who they are, which computer it is for, the topics they
 * asked about, in order, and the last message it had no answer to. It holds the
 * whole conversation's memory: a responder needs nothing else.
 */
interface ConversationState {
  persona: Persona | null;
  computer: Computer | null;
  topicIds: string[];
  unansweredMessage: string | null;
}

export default ConversationState;
