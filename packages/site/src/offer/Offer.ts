import type { z } from "astro/zod";
import type offerSchema from "./offerSchema.ts";

/** The offer, as its content file states it. */
type Offer = z.infer<typeof offerSchema>;

export default Offer;
