/**
 * The element of the widget that the selector names. `SalesAssistant.astro`
 * renders every one the script asks for, so a missing one is a mistake in the
 * component, which this names.
 */
export default function requiredElement<Found extends Element>(
  root: Element,
  selector: string,
): Found {
  const element = root.querySelector<Found>(selector);
  if (element === null) {
    throw new Error(`The sales assistant has no ${selector}.`);
  }
  return element;
}
