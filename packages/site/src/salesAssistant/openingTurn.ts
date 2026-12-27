import type AssistantTurn from "./AssistantTurn.ts";
import type ConversationState from "./ConversationState.ts";
import nextPrompt from "./nextPrompt.ts";
import type SalesAssistantContent from "./SalesAssistantContent.ts";

/**
 * How the assistant opens a conversation, before the visitor says anything: it
 * says what it is, an automated assistant, and asks who they are.
 */
export default function openingTurn(
  content: SalesAssistantContent,
): AssistantTurn {
  const state: ConversationState = {
    persona: null,
    computer: null,
    topicIds: [],
    unansweredMessage: null,
  };
  const prompt = nextPrompt(state, content);
  return {
    state,
    texts: [content.greeting, prompt.text],
    quickReplies: prompt.quickReplies,
    links: [],
  };
}
