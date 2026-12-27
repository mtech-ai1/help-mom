import { expect, it } from "vitest";
import whatsAppUrl from "./whatsAppUrl.ts";

it("links to the number's chat with the Hebrew message encoded in the address", () => {
  // Exercise
  const url = whatsAppUrl("972500000000", "שלום, אשמח לפרטים");

  // Verify
  expect(url).toBe(
    "https://wa.me/972500000000?text=%D7%A9%D7%9C%D7%95%D7%9D%2C%20%D7%90%D7%A9%D7%9E%D7%97%20%D7%9C%D7%A4%D7%A8%D7%98%D7%99%D7%9D",
  );
});

it("keeps a message of several lines, its line breaks encoded", () => {
  // Exercise
  const url = whatsAppUrl("972500000000", "one\ntwo");

  // Verify
  expect(new URL(url).searchParams.get("text")).toBe("one\ntwo");
});
