import type AssistantTurn from "../AssistantTurn.ts";
import type ConversationState from "../ConversationState.ts";
import localSalesAssistantResponder from "../localSalesAssistantResponder.ts";
import openingTurn from "../openingTurn.ts";
import type SalesAssistantResponder from "../SalesAssistantResponder.ts";
import type SalesAssistantSetup from "../SalesAssistantSetup.ts";
import type VisitorMessage from "../VisitorMessage.ts";
import appendLinks from "./appendLinks.ts";
import appendMessage from "./appendMessage.ts";
import keepFocusWithin from "./keepFocusWithin.ts";
import requiredElement from "./requiredElement.ts";

/**
 * Makes the sales assistant that `SalesAssistant.astro` renders work: its
 * button opens the panel and closes it, as does Escape; the panel keeps the
 * keyboard's focus while open and gives it back to the button; and each message
 * the visitor types, or quick reply they pick, goes to the responder, whose
 * turn the log shows. It holds no text and decides no answer: the texts are the
 * setup's, which the page hands it in `data-setup`, written there by the site's
 * own build from validated content, and the answers are the responder's.
 * Another responder, such as one that asks a server, takes the local one's
 * place here.
 */
export default function mountSalesAssistant(
  root: HTMLElement,
  responderOf: (
    setup: SalesAssistantSetup,
  ) => SalesAssistantResponder = localSalesAssistantResponder,
): void {
  const setup = JSON.parse(root.dataset["setup"] ?? "") as SalesAssistantSetup;
  const { content } = setup;
  const respond = responderOf(setup);
  const launcher = requiredElement<HTMLButtonElement>(
    root,
    ".sales-assistant-launcher",
  );
  const panel = requiredElement<HTMLElement>(root, ".sales-assistant-panel");
  const closeButton = requiredElement<HTMLButtonElement>(
    root,
    ".sales-assistant-close",
  );
  const log = requiredElement<HTMLElement>(root, ".sales-assistant-log");
  const quickReplies = requiredElement<HTMLElement>(
    root,
    ".sales-assistant-quick-replies",
  );
  const form = requiredElement<HTMLFormElement>(root, ".sales-assistant-form");
  const input = requiredElement<HTMLInputElement>(form, "input");

  let state: ConversationState | undefined;

  const closePanel = () => {
    panel.hidden = true;
    launcher.setAttribute("aria-expanded", "false");
    launcher.focus();
  };

  const showTurn = (turn: AssistantTurn) => {
    state = turn.state;
    for (const text of turn.texts) {
      appendMessage(log, "assistant", content.assistantName, text);
    }
    appendLinks(log, turn.links, closePanel);
    quickReplies.replaceChildren(
      ...turn.quickReplies.map((quickReply) => {
        const button = document.createElement("button");
        button.type = "button";
        button.textContent = quickReply.label;
        button.addEventListener("click", () => {
          void send({ text: quickReply.label, quickReplyId: quickReply.id });
        });
        return button;
      }),
    );
    // Once more, now that the quick replies have taken their room from the
    // log.
    log.scrollTop = log.scrollHeight;
  };

  const send = async (visitorMessage: VisitorMessage) => {
    if (state === undefined) {
      return;
    }
    appendMessage(log, "visitor", content.visitorName, visitorMessage.text);
    showTurn(await respond(state, visitorMessage));
    input.focus();
  };

  const openPanel = () => {
    panel.hidden = false;
    launcher.setAttribute("aria-expanded", "true");
    if (state === undefined) {
      showTurn(openingTurn(content));
    }
    input.focus();
  };

  launcher.addEventListener("click", () => {
    if (panel.hidden) {
      openPanel();
    } else {
      closePanel();
    }
  });
  closeButton.addEventListener("click", closePanel);
  panel.addEventListener("keydown", (event) => {
    if (event.key === "Escape") {
      closePanel();
    } else {
      keepFocusWithin(panel, event);
    }
  });
  form.addEventListener("submit", (event) => {
    event.preventDefault();
    const text = input.value.trim();
    if (text === "") {
      return;
    }
    input.value = "";
    void send({ text });
  });
}
