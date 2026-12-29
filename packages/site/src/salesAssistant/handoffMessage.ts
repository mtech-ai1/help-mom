import type ConversationState from "./ConversationState.ts";
import type SalesAssistantContent from "./SalesAssistantContent.ts";

/** A message that the assistant could not answer is quoted no longer than this. */
const LONGEST_QUOTED_MESSAGE = 200;

/**
 * The message that the WhatsApp link opens WhatsApp with: what the visitor told
 * the assistant, one line each, so that the person who answers need not ask
 * again. A line whose fact the assistant has not learnt is left out.
 */
export default function handoffMessage(
  state: ConversationState,
  content: Pick<
    SalesAssistantContent,
    "handoffMessage" | "topics" | "computers"
  >,
): string {
  const { handoffMessage: texts } = content;
  const topicSummaries = state.topicIds.flatMap((topicId) => {
    const topic = content.topics.find(({ id }) => id === topicId);
    return topic ? [topic.summary] : [];
  });
  return [
    texts.opening,
    ...(state.persona === null ? [] : [texts.personas[state.persona]]),
    ...(state.computer === null
      ? []
      : [
          `${texts.computerPrefix} ${content.computers[state.computer].summary}`,
        ]),
    ...(topicSummaries.length === 0
      ? []
      : [`${texts.topicsPrefix} ${topicSummaries.join(", ")}`]),
    ...(state.unansweredMessage === null
      ? []
      : [
          `${texts.unansweredPrefix} ${state.unansweredMessage.slice(0, LONGEST_QUOTED_MESSAGE)}`,
        ]),
  ].join("\n");
}
