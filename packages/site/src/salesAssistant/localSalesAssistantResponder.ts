import nextTurn from "./nextTurn.ts";
import type SalesAssistantResponder from "./SalesAssistantResponder.ts";
import type SalesAssistantSetup from "./SalesAssistantSetup.ts";

/**
 * The responder that answers in the visitor's browser, by matching their words
 * against the content's knowledge base: no server, and no key.
 */
export default function localSalesAssistantResponder(
  setup: SalesAssistantSetup,
): SalesAssistantResponder {
  return (state, visitorMessage) =>
    Promise.resolve(nextTurn(setup, state, visitorMessage));
}
