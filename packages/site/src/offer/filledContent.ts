import filledText from "./filledText.ts";

/**
 * The content with the placeholders of every text in it filled, however deep:
 * its objects and lists keep their shape.
 */
export default function filledContent<Content>(
  content: Content,
  placeholders: Record<string, string>,
): Content {
  if (typeof content === "string") {
    return filledText(content, placeholders) as Content;
  }
  if (Array.isArray(content)) {
    return content.map((item: unknown) =>
      filledContent(item, placeholders),
    ) as Content;
  }
  if (typeof content === "object" && content !== null) {
    return Object.fromEntries(
      Object.entries(content).map(([key, value]) => [
        key,
        filledContent(value, placeholders),
      ]),
    ) as Content;
  }
  return content;
}
