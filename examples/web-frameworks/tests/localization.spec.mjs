import { test, expect } from "@playwright/test";

test("built React and Svelte clients independently switch language without inference", async ({ page }) => {
  const errors = [];
  const unexpected = [];
  page.on("pageerror", (error) => errors.push(error.message));
  await page.route("**/*", (route) => {
    const url = new URL(route.request().url());
    if (url.origin === "http://127.0.0.1:4173" && !url.pathname.startsWith("/v1/")) {
      return route.continue();
    }
    unexpected.push(url.origin + url.pathname);
    return route.abort();
  });

  await page.goto("/");
  for (const framework of ["React", "Svelte"]) {
    const panel = page.getByRole("region", { name: framework + " sample" });
    const other = page.getByRole("region", { name: (framework === "React" ? "Svelte" : "React") + " sample" });
    const language = panel.getByLabel("Language");
    const button = panel.locator('[data-command="file.save"]');
    const count = panel.locator("output");

    await expect(panel.getByRole("heading", { level: 3 })).toHaveText("Painting workspace");
    await expect(button).toHaveText("Save");
    await expect(panel.locator('p[role="status"]')).toHaveText("Saved test <image>");
    await button.click();
    await expect(count).toHaveText("1");

    await language.selectOption("fr");
    await expect(panel.getByRole("heading", { level: 3 })).toHaveText("Atelier de peinture");
    await expect(button).toHaveAccessibleName("Enregistrer");
    await expect(panel.locator('p[role="status"]')).toHaveText("test <image> enregistré");
    await expect(other.locator('[data-command="file.save"]')).toHaveText("Save");
    await expect(panel.locator("image")).toHaveCount(0);
    await button.click();
    await expect(count).toHaveText("2");

    await language.selectOption("fr-CA");
    await expect(button).toHaveAccessibleName("Enregistrer");
    await language.selectOption("de");
    await expect(button).toHaveAccessibleName("Save");
    await expect(panel.locator('p[role="status"]')).toHaveText("Saved test <image>");
    await language.selectOption("en");
    await expect(count).toHaveText("2");
  }
  expect(errors).toEqual([]);
  expect(unexpected).toEqual([]);
});
