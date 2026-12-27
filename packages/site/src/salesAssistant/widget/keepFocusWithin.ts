const FOCUSABLE = "a[href], button:not([disabled]), input, [tabindex='0']";

/**
 * Keeps the keyboard's focus within the panel while it is open, as a dialog
 * does: Tab from its last control goes to its first, and Shift+Tab from its
 * first to its last.
 */
export default function keepFocusWithin(
  panel: HTMLElement,
  event: KeyboardEvent,
): void {
  if (event.key !== "Tab") {
    return;
  }
  const focusable = [...panel.querySelectorAll<HTMLElement>(FOCUSABLE)].filter(
    (element) => element.offsetParent !== null,
  );
  const first = focusable[0];
  const last = focusable.at(-1);
  if (first === undefined || last === undefined) {
    return;
  }
  const focused = document.activeElement;
  if (event.shiftKey && (focused === first || !panel.contains(focused))) {
    event.preventDefault();
    last.focus();
  } else if (
    !event.shiftKey &&
    (focused === last || !panel.contains(focused))
  ) {
    event.preventDefault();
    first.focus();
  }
}
