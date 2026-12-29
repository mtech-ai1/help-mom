import emailUrl from "../offer/emailUrl.ts";
import whatsAppUrl from "../offer/whatsAppUrl.ts";
import type AssistantTurn from "./AssistantTurn.ts";
import type ConversationState from "./ConversationState.ts";
import handoffMessage from "./handoffMessage.ts";
import type SalesAssistantSetup from "./SalesAssistantSetup.ts";

/**
 * The links that hand the visitor to a person: WhatsApp, with the summary of
 * the conversation already written, and an email, for who has no WhatsApp.
 */
export default function handoffLinks(
  state: ConversationState,
  setup: SalesAssistantSetup,
): AssistantTurn["links"] {
  const { content } = setup;
  return [
    {
      kind: "whatsApp",
      label: content.links.whatsApp,
      url: whatsAppUrl(setup.whatsAppNumber, handoffMessage(state, content)),
    },
    {
      kind: "email",
      label: content.links.email,
      url: emailUrl(setup.email, content.emailSubject),
    },
  ];
}
