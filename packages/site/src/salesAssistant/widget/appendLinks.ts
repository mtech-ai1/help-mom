import type AssistantTurn from "../AssistantTurn.ts";

/**
 * Adds a turn's links to the log, under its messages: WhatsApp, the main one,
 * as a button that opens in a new tab, and the others as plain links. A link
 * within the page closes the panel, so that the visitor sees where it led.
 */
export default function appendLinks(
  log: HTMLElement,
  links: AssistantTurn["links"],
  closePanel: () => void,
): void {
  if (links.length === 0) {
    return;
  }
  const list = document.createElement("p");
  list.className = "sales-assistant-links";
  for (const link of links) {
    const anchor = document.createElement("a");
    anchor.href = link.url;
    anchor.textContent = link.label;
    anchor.dataset["kind"] = link.kind;
    if (link.kind === "whatsApp") {
      anchor.className = "button button-small";
      anchor.target = "_blank";
      anchor.rel = "noopener";
    }
    if (link.url.startsWith("#")) {
      anchor.addEventListener("click", closePanel);
    }
    list.append(anchor);
  }
  log.append(list);
  log.scrollTop = log.scrollHeight;
}
