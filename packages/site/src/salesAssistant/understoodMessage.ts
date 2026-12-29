import type Computer from "./Computer.ts";
import type ConversationState from "./ConversationState.ts";
import bestMatch from "./matching/bestMatch.ts";
import normalizedWords from "./matching/normalizedWords.ts";
import type Persona from "./Persona.ts";
import type SalesAssistantContent from "./SalesAssistantContent.ts";
import type VisitorMessage from "./VisitorMessage.ts";

/** What the assistant makes of one message: any of these, or none. */
interface UnderstoodMessage {
  wantsHuman: boolean;
  persona: Persona | undefined;
  computer: Computer | undefined;
  topic: SalesAssistantContent["topics"][number] | undefined;
}

/**
 * What a visitor's message means. A quick reply means exactly what its id says.
 * Typed text is matched against the content's phrases, and may say several
 * things at once, as "אמא שלי על ווינדוס, כמה זה עולה?" does: who the visitor
 * is, only while the assistant does not know, since "אמא" comes up in many
 * later questions; which computer, at any time; and a topic.
 */
export default function understoodMessage(
  state: ConversationState,
  visitorMessage: VisitorMessage,
  content: Pick<
    SalesAssistantContent,
    "personas" | "computers" | "topics" | "human"
  >,
): UnderstoodMessage {
  const personas = Object.entries(content.personas).map(
    ([persona, { phrases }]) => ({ persona: persona as Persona, phrases }),
  );
  const computers = Object.entries(content.computers).map(
    ([computer, { phrases }]) => ({ computer: computer as Computer, phrases }),
  );
  if (visitorMessage.quickReplyId !== undefined) {
    const [quickReplyKind, quickReplyValue] =
      visitorMessage.quickReplyId.split(":");
    return {
      wantsHuman: quickReplyKind === "human",
      persona:
        quickReplyKind === "persona"
          ? personas.find(({ persona }) => persona === quickReplyValue)?.persona
          : undefined,
      computer:
        quickReplyKind === "computer"
          ? computers.find(({ computer }) => computer === quickReplyValue)
              ?.computer
          : undefined,
      topic:
        quickReplyKind === "topic"
          ? content.topics.find((topic) => topic.id === quickReplyValue)
          : undefined,
    };
  }
  const visitorWords = normalizedWords(visitorMessage.text);
  return {
    wantsHuman: bestMatch(visitorWords, [content.human]) !== undefined,
    persona:
      state.persona === null
        ? bestMatch(visitorWords, personas)?.persona
        : undefined,
    computer: bestMatch(visitorWords, computers)?.computer,
    topic: bestMatch(visitorWords, content.topics),
  };
}
