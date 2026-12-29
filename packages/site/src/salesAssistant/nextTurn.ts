import type AssistantTurn from "./AssistantTurn.ts";
import type ConversationState from "./ConversationState.ts";
import handoffLinks from "./handoffLinks.ts";
import nextPrompt from "./nextPrompt.ts";
import type SalesAssistantSetup from "./SalesAssistantSetup.ts";
import understoodMessage from "./understoodMessage.ts";
import type VisitorMessage from "./VisitorMessage.ts";

/**
 * The assistant's turn after a visitor's message: it takes in what the message
 * says of who they are and of their computer, answers the topic it asks about,
 * and asks for what it still does not know. On Windows, where the desktop app
 * does not run, it says so and offers the waiting list. When the visitor asks
 * for a person, or when it understands nothing, it hands off to one, with a
 * summary of the conversation: it says that it has no answer, and never makes
 * one up.
 */
export default function nextTurn(
  setup: SalesAssistantSetup,
  state: ConversationState,
  visitorMessage: VisitorMessage,
): AssistantTurn {
  const { content } = setup;
  const understood = understoodMessage(state, visitorMessage, content);
  const understoodNothing =
    !understood.wantsHuman &&
    understood.persona === undefined &&
    understood.computer === undefined &&
    understood.topic === undefined;
  const newState: ConversationState = {
    persona: understood.persona ?? state.persona,
    computer: understood.computer ?? state.computer,
    topicIds:
      understood.topic === undefined ||
      state.topicIds.includes(understood.topic.id)
        ? state.topicIds
        : [...state.topicIds, understood.topic.id],
    unansweredMessage: understoodNothing
      ? visitorMessage.text
      : state.unansweredMessage,
  };
  const prompt = nextPrompt(newState, content);
  if (understood.wantsHuman || understoodNothing) {
    return {
      state: newState,
      texts: [understoodNothing ? content.noMatch : content.human.reply],
      quickReplies: prompt.quickReplies,
      links: handoffLinks(newState, setup),
    };
  }
  const topicAnswer =
    understood.topic === undefined
      ? undefined
      : newState.persona === "parent"
        ? (understood.topic.answerForParent ?? understood.topic.answer)
        : understood.topic.answer;
  return {
    state: newState,
    texts: [
      ...(understood.persona === undefined
        ? []
        : [content.personas[understood.persona].reply]),
      ...(understood.computer === undefined
        ? []
        : [content.computers[understood.computer].reply]),
      ...(topicAnswer === undefined ? [] : [topicAnswer]),
      prompt.text,
    ],
    quickReplies: prompt.quickReplies,
    links:
      understood.computer === "windows"
        ? [
            {
              kind: "windowsWaitingList",
              label: content.links.windowsWaitingList,
              url: setup.windowsWaitingListUrl,
            },
            ...handoffLinks(newState, setup),
          ]
        : [],
  };
}
