import { z } from "astro/zod";

/** A notice of the legal footer: its title, and its text under it. */
const legalNotice = z.object({ title: z.string(), text: z.string() });

/**
 * The offer that the landing pages and the sales assistant sell: every
 * commercial term and contact detail, in one place, each a field of its own, so
 * that no page or component states one itself. Their texts name a term by its
 * placeholder, which `filledText` fills. The developer has still to confirm
 * every value: the content file marks each `TO CONFIRM`.
 */
export default z.object({
  /**
   * The product's name on the landing pages and in the sales assistant. The
   * fork is to have a name of its own: changing it here changes it there.
   */
  brandName: z.string(),
  /** Who sells and installs it in Israel, as the legal footer names them. */
  businessName: z.string(),
  /** The business's registration, with its number, as an invoice writes it. */
  businessRegistration: z.string(),
  businessAddress: z.string(),
  /** WhatsApp's number, in international form, digits only: `wa.me` takes it. */
  whatsAppNumber: z.string().regex(/^\d{8,15}$/),
  /** The same number as people in Israel write it. */
  phoneNumber: z.string(),
  email: z.email(),
  /** The one-time price of the installation, in shekels, VAT included. */
  priceShekels: z.number().int().positive(),
  /** How many days the buyer has to ask for the money back. */
  guaranteeDays: z.number().int().positive(),
  /** How many installations the business takes on in a week. */
  weeklyInstallationSlots: z.number().int().positive(),
  /** The default shortcut key, which the pages show in a keycap. */
  shortcutKey: z.string(),
  /** The legal footer, under every landing page. */
  legal: z.object({
    heading: z.string(),
    businessDetails: legalNotice,
    accessibility: legalNotice,
    cancellation: legalNotice,
    contactConsent: legalNotice,
  }),
});
