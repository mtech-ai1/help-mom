import { z } from "astro/zod";

/** A title and the text under it. */
const titledText = z.object({ title: z.string(), text: z.string() });

/** A section that is a heading over one text. */
const headedText = z.object({ heading: z.string(), text: z.string() });

/**
 * A landing page, which sells the offer to one audience, in the order of a
 * direct-response page: the outcome they want, the pain in their own words, how
 * it works, the demos as proof, what the offer holds, the guarantee, why the
 * places are few, the objections, and one call to action throughout. Every
 * field is plain text; a text names a term of the offer by its placeholder,
 * such as `{price}`, which `offerPlaceholders` lists, and never states one.
 */
export default z.object({
  /** The page's address, under its language's: Latin letters and hyphens. */
  slug: z.string().regex(/^[a-z]+(-[a-z]+)*$/),
  /**
   * Whom the page speaks to: the adult children, who buy for a parent, or the
   * parents themselves, whose page has larger type and fewer words.
   */
  audience: z.enum(["children", "parents"]),
  /** As the browser's tab and link previews show it. */
  title: z.string(),
  description: z.string(),
  hero: z.object({
    /** Over the headline: whom the page is for. */
    eyebrow: z.string(),
    /** The outcome they want. */
    heading: z.string(),
    lead: z.string(),
  }),
  /**
   * The one call to action, which every section that asks for it repeats: the
   * WhatsApp button's label, the message it opens WhatsApp with, the line under
   * the button, and the ways around WhatsApp, each a link's label: an email,
   * with its subject, and, where the page offers it, a phone call.
   */
  callToAction: z.object({
    label: z.string(),
    whatsAppMessage: z.string(),
    note: z.string(),
    emailLabel: z.string(),
    emailSubject: z.string(),
    phoneLabel: z.string().optional(),
  }),
  pain: z.object({
    heading: z.string(),
    points: z.array(z.string()).min(1),
    closing: z.string(),
  }),
  mechanism: z.object({
    heading: z.string(),
    /** Press the key, ask aloud, see where to click. */
    steps: z.array(titledText).length(3),
    /** That it only points, and never clicks for them. */
    promise: titledText,
  }),
  /** Over the demos, the page's proof: there are no testimonials. */
  demo: headedText,
  offer: z.object({
    heading: z.string(),
    items: z.array(titledText).min(1),
    priceLabel: z.string(),
    price: z.string(),
    priceNote: z.string(),
  }),
  guarantee: headedText,
  /** Why the places are few: the true reason, and no countdown. */
  urgency: headedText,
  faq: z.object({
    heading: z.string(),
    questions: z
      .array(z.object({ question: z.string(), answer: z.string() }))
      .min(1),
    /** The label of the link to the privacy policy, under the questions. */
    privacyLink: z.string(),
  }),
  /**
   * For a visitor whose computer runs Windows, where the desktop app does not
   * run yet: the Windows waiting list, with its form's texts, as the home
   * page's schema describes them. `{email}` in `joinedDetail` is the visitor's
   * address, which the form fills.
   */
  windows: z.object({
    heading: z.string(),
    text: z.string(),
    waitingList: z.object({
      heading: z.string(),
      emailLabel: z.string(),
      notifyMe: z.string(),
      shortNotifyMe: z.string(),
      invalidEmail: z.string(),
      failed: z.string(),
      joined: z.string(),
      joinedDetail: z.string().includes("{email}"),
    }),
  }),
  closing: headedText,
});
