import { expect, test } from "@playwright/test";

test("sign-in stays reachable above a keyboard that only resizes the visual viewport", async ({
  page,
}) => {
  await page.setViewportSize({ width: 393, height: 820 });
  await page.goto("/");
  await page
    .getByRole("button", { name: "Sign In", exact: true })
    .first()
    .click();
  const dialog = page.getByRole("dialog");
  const password = dialog.locator("#signin-password");
  await expect(dialog.locator("#signin-email")).toBeFocused();

  // Keep the layout viewport tall, as in Android Chrome with the keyboard up.
  await page.evaluate(() => {
    const viewport = window.visualViewport!;
    Object.defineProperty(viewport, "height", {
      configurable: true,
      value: 460,
    });
    Object.defineProperty(viewport, "offsetTop", {
      configurable: true,
      value: 32,
    });
    viewport.dispatchEvent(new Event("resize"));
    viewport.dispatchEvent(new Event("scroll"));
  });
  await expect
    .poll(() =>
      dialog.evaluate((el) => {
        const rect = el.getBoundingClientRect();
        return rect.top >= 32 && rect.bottom <= 492;
      }),
    )
    .toBe(true);
  await password.tap();
  await expect(password).toBeFocused();
  const submit = dialog.locator('button[type="submit"]');
  expect(
    await submit.evaluate((el) => el.getBoundingClientRect().bottom),
  ).toBeLessThanOrEqual(492);

  // On a shorter screen the last action must be reachable by touch.
  await page.evaluate(() => {
    const viewport = window.visualViewport!;
    Object.defineProperty(viewport, "height", {
      configurable: true,
      value: 280,
    });
    viewport.dispatchEvent(new Event("resize"));
  });
  await expect
    .poll(() => dialog.evaluate((el) => el.clientHeight))
    .toBeLessThan(280);
  const cdp = await page.context().newCDPSession(page);
  for (const y of [255, 210, 165, 120, 75]) {
    await cdp.send("Input.dispatchTouchEvent", {
      type: y === 255 ? "touchStart" : "touchMove",
      touchPoints: [{ x: 190, y }],
    });
  }
  await cdp.send("Input.dispatchTouchEvent", {
    type: "touchEnd",
    touchPoints: [],
  });
  await expect
    .poll(() =>
      submit.evaluate((el) => {
        const { top, bottom } = el.getBoundingClientRect();
        return top >= 32 && bottom <= 312;
      }),
    )
    .toBe(true);
});
