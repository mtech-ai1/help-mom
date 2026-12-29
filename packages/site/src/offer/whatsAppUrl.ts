/**
 * The link that opens a WhatsApp chat with the number, in international form
 * and digits only, with the message already written, for the visitor to send.
 */
export default function whatsAppUrl(
  whatsAppNumber: string,
  message: string,
): string {
  return `https://wa.me/${whatsAppNumber}?text=${encodeURIComponent(message)}`;
}
