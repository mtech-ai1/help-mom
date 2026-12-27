/**
 * The text with each `{placeholder}` replaced by its value. A placeholder
 * without a value is a mistake in the content: the build fails on it, rather
 * than publish a page with a brace in it.
 */
export default function filledText(
  text: string,
  placeholders: Record<string, string>,
): string {
  return text.replaceAll(/\{(\w+)\}/g, (_, name: string) => {
    const value = placeholders[name];
    if (value === undefined) {
      throw new Error(`No value for the placeholder {${name}} in "${text}".`);
    }
    return value;
  });
}
