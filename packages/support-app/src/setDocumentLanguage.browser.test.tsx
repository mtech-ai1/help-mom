import "./supportApp.css";
import { expect, it, vi } from "vitest";
import { render } from "vitest-browser-react";
import { page } from "vitest/browser";
import SavedNames from "./app/SavedNames.ts";
import CodePage from "./keyPages/CodePage.tsx";
import setDocumentLanguage from "./setDocumentLanguage.ts";
import SupportApp from "./SupportApp.tsx";
import FakeRelayServer from "./testing/FakeRelayServer.ts";
import TextsContext from "./texts/TextsContext.ts";
import textsFor from "./texts/textsFor.ts";

it("writes the document from right to left in Hebrew", () => {
  // Exercise
  setDocumentLanguage("he");

  // Verify
  expect(document.documentElement.dir).toBe("rtl");
  expect(document.documentElement.lang).toBe("he");
});

it("writes the document from left to right in English", () => {
  // Exercise
  setDocumentLanguage("en");

  // Verify
  expect(document.documentElement.dir).toBe("ltr");
  expect(document.documentElement.lang).toBe("en");
});

it("shows the support app's first page in Hebrew, written from right to left", async () => {
  // Setup SUT
  localStorage.clear();
  setDocumentLanguage("he");

  // Exercise
  await render(
    <TextsContext value={textsFor("he")}>
      <SupportApp
        savedNames={new SavedNames()}
        relayUrl="ws://relay.test"
        openSocket={new FakeRelayServer().openSocket}
      />
    </TextsContext>,
  );

  // Verify
  const heading = page.getByRole("heading", {
    name: "עזרה מרחוק למשתמשי Cyrano",
  });
  await expect.element(heading).toBeVisible();
  expect(getComputedStyle(heading.element()).direction).toBe("rtl");
});

it("puts each choice's icon on the right of its label in Hebrew", async () => {
  // Setup SUT
  localStorage.clear();
  setDocumentLanguage("he");

  // Exercise
  await render(
    <TextsContext value={textsFor("he")}>
      <SupportApp
        savedNames={new SavedNames()}
        relayUrl="ws://relay.test"
        openSocket={new FakeRelayServer().openSocket}
      />
    </TextsContext>,
  );

  // Verify
  const haveCodeChoice = page
    .getByRole("button", { name: "יש לי קוד" })
    .element();
  const iconBounds = haveCodeChoice
    .querySelector(".choice-icon")!
    .getBoundingClientRect();
  const labelBounds = haveCodeChoice
    .querySelector(".choice-label")!
    .getBoundingClientRect();
  expect(iconBounds.left).toBeGreaterThanOrEqual(labelBounds.right);
});

it("points each choice's chevron to the left in Hebrew", async () => {
  // Setup SUT
  localStorage.clear();
  setDocumentLanguage("he");

  // Exercise
  await render(
    <TextsContext value={textsFor("he")}>
      <SupportApp
        savedNames={new SavedNames()}
        relayUrl="ws://relay.test"
        openSocket={new FakeRelayServer().openSocket}
      />
    </TextsContext>,
  );

  // Verify
  const chevron = page
    .getByRole("button", { name: "יש לי קוד" })
    .element()
    .querySelector(":scope > svg")!;
  // The matrix of a mirror across the vertical axis.
  expect(getComputedStyle(chevron).transform).toBe("matrix(-1, 0, 0, 1, 0, 0)");
});

it("writes the pairing code's field from left to right in Hebrew", async () => {
  // Setup SUT
  setDocumentLanguage("he");

  // Exercise
  await render(
    <TextsContext value={textsFor("he")}>
      <CodePage
        receiveSupportKey={vi.fn()}
        onReceived={vi.fn()}
        onBack={vi.fn()}
      />
    </TextsContext>,
  );

  // Verify
  const codeInput = page.getByLabelText("הקוד").element();
  expect(getComputedStyle(codeInput).direction).toBe("ltr");
});
