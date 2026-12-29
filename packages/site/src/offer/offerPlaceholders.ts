import type Offer from "./Offer.ts";

/**
 * The text as it is typed, left to right, whatever the direction of the
 * sentence around it: between Unicode's left-to-right isolate and its end.
 * Without them a right-to-left sentence shows the groups of a phone number in
 * the wrong order.
 */
function leftToRight(text: string): string {
  return `\u2066${text}\u2069`;
}

/**
 * The offer's terms by the placeholders that the texts name them with, each as
 * the text shows it: `{price}` is the price with the shekel sign, in the Hebrew
 * locale's digits.
 */
export default function offerPlaceholders(
  offer: Offer,
): Record<string, string> {
  return {
    brand: offer.brandName,
    business: offer.businessName,
    businessRegistration: offer.businessRegistration,
    businessAddress: offer.businessAddress,
    price: `${new Intl.NumberFormat("he-IL").format(offer.priceShekels)} ₪`,
    guaranteeDays: String(offer.guaranteeDays),
    slots: String(offer.weeklyInstallationSlots),
    phone: leftToRight(offer.phoneNumber),
    email: leftToRight(offer.email),
    key: offer.shortcutKey,
  };
}
