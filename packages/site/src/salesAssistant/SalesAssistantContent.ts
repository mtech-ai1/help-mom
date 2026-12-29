import type { z } from "astro/zod";
import type salesAssistantSchema from "./salesAssistantSchema.ts";

/** The sales assistant's texts and knowledge base, as its content file has them. */
type SalesAssistantContent = z.infer<typeof salesAssistantSchema>;

export default SalesAssistantContent;
