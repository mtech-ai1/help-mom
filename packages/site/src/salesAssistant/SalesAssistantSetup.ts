import type SalesAssistantContent from "./SalesAssistantContent.ts";

/**
 * All that the sales assistant answers from, which the page hands to its
 * script: its texts, the offer's placeholders already filled, and where its
 * links lead.
 */
interface SalesAssistantSetup {
  content: SalesAssistantContent;
  /** WhatsApp's number, in international form, digits only. */
  whatsAppNumber: string;
  email: string;
  /** The Windows waiting list's form, on the page. */
  windowsWaitingListUrl: string;
}

export default SalesAssistantSetup;
