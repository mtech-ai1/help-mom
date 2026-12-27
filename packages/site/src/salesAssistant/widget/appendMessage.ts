/**
 * Adds a message to the log, as text, never as markup, with its speaker's name
 * before it for assistive technology only, and scrolls the log down to it.
 */
export default function appendMessage(
  log: HTMLElement,
  speaker: "assistant" | "visitor",
  speakerName: string,
  text: string,
): void {
  const message = document.createElement("p");
  message.className = "sales-assistant-message";
  message.dataset["speaker"] = speaker;
  const name = document.createElement("span");
  name.className = "sales-assistant-label";
  name.textContent = `${speakerName}: `;
  // The message takes its own direction from its first letter: a visitor may
  // type in English on the Hebrew page.
  const body = document.createElement("span");
  body.dir = "auto";
  body.textContent = text;
  message.append(name, body);
  log.append(message);
  log.scrollTop = log.scrollHeight;
}
