import { expect, it } from "vitest";
import offerPlaceholders from "./offerPlaceholders.ts";

it("writes the price with the shekel sign after the number", () => {
  // Exercise
  const placeholders = offerPlaceholders({
    brandName: "Guide",
    businessName: "Business",
    businessRegistration: "Registration 1",
    businessAddress: "Address",
    whatsAppNumber: "972500000000",
    phoneNumber: "050-000-0000",
    email: "hello@example.com",
    priceShekels: 1390,
    guaranteeDays: 30,
    weeklyInstallationSlots: 8,
    shortcutKey: "F12",
    legal: {
      heading: "Legal",
      businessDetails: { title: "Business", text: "Details" },
      accessibility: { title: "Accessibility", text: "Statement" },
      cancellation: { title: "Cancellation", text: "Policy" },
      contactConsent: { title: "Consent", text: "Wording" },
    },
  });

  // Verify
  expect(placeholders["price"]).toBe("1,390 ₪");
});

it("keeps the phone number left to right inside a right-to-left sentence", () => {
  // Exercise
  const placeholders = offerPlaceholders({
    brandName: "Guide",
    businessName: "Business",
    businessRegistration: "Registration 1",
    businessAddress: "Address",
    whatsAppNumber: "972500000000",
    phoneNumber: "050-000-0000",
    email: "hello@example.com",
    priceShekels: 390,
    guaranteeDays: 30,
    weeklyInstallationSlots: 8,
    shortcutKey: "F12",
    legal: {
      heading: "Legal",
      businessDetails: { title: "Business", text: "Details" },
      accessibility: { title: "Accessibility", text: "Statement" },
      cancellation: { title: "Cancellation", text: "Policy" },
      contactConsent: { title: "Consent", text: "Wording" },
    },
  });

  // Verify
  expect(placeholders["phone"]).toBe("\u2066050-000-0000\u2069");
});
