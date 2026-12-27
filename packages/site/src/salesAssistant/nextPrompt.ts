import type AssistantTurn from "./AssistantTurn.ts";
import type ConversationState from "./ConversationState.ts";
import type SalesAssistantContent from "./SalesAssistantContent.ts";

/** How many topics the quick replies offer at once, besides a person. */
const OFFERED_TOPIC_COUNT = 4;

const PERSONAS = ["child", "parent", "other"] as const;
const COMPUTERS = ["mac", "windows", "linux", "unknown"] as const;

/**
 * What the assistant asks next, with its quick replies: who the visitor is,
 * while it does not know; then which computer; then what they would like to
 * hear about, of the topics they have not asked about yet, or a person.
 */
export default function nextPrompt(
  state: ConversationState,
  content: Pick<
    SalesAssistantContent,
    | "personaQuestion"
    | "personas"
    | "computerQuestions"
    | "computers"
    | "topicsPrompt"
    | "topics"
    | "human"
  >,
): { text: string; quickReplies: AssistantTurn["quickReplies"] } {
  if (state.persona === null) {
    return {
      text: content.personaQuestion,
      quickReplies: PERSONAS.map((persona) => ({
        id: `persona:${persona}`,
        label: content.personas[persona].label,
      })),
    };
  }
  if (state.computer === null) {
    return {
      text: content.computerQuestions[state.persona],
      quickReplies: COMPUTERS.map((computer) => ({
        id: `computer:${computer}`,
        label: content.computers[computer].label,
      })),
    };
  }
  return {
    text: content.topicsPrompt,
    quickReplies: [
      ...content.topics
        .filter((topic) => !state.topicIds.includes(topic.id))
        .slice(0, OFFERED_TOPIC_COUNT)
        .map((topic) => ({ id: `topic:${topic.id}`, label: topic.label })),
      { id: "human", label: content.human.label },
    ],
  };
}
