// Run against an isolated Ignite preview with two tickets:
// node ignite/crates/ignite_hub/tests/dashboard-ticket-copy.mjs http://127.0.0.1:<port> <id> <other-id> [screenshot-dir]
// Set PLAYWRIGHT_MODULE to the installed Playwright entry point if needed.
import assert from "node:assert/strict";
import path from "node:path";

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ?? "playwright");
const [origin, id, otherId, outDir] = process.argv.slice(2);
assert.match(origin ?? "", /^http:\/\/127\.0\.0\.1:\d+$/);
assert.ok(id && otherId && id !== otherId, "Pass two different ticket IDs");

const browser = await chromium.launch({ channel: "chrome" });
try {
    for (const colorScheme of ["dark", "light"]) {
        const context = await browser.newContext({
            viewport: { width: 1180, height: 788 },
            deviceScaleFactor: 2,
            isMobile: true,
            hasTouch: true,
            colorScheme,
            permissions: ["clipboard-read", "clipboard-write"],
            extraHTTPHeaders: { "Tailscale-User-Login": "dashboard-test@example.com" },
        });
        const page = await context.newPage();
        const heading = page.locator(".c-titleblock");
        const status = heading.getByRole("status");
        const copyButton = (ticket) => heading.getByRole("button", { name: `Copy ticket ID ${ticket}`, exact: true });
        const setClipboard = () => page.evaluate(() => navigator.clipboard.writeText("previous clipboard value"));
        const readClipboard = () => page.evaluate(() => navigator.clipboard.readText());

        assert.ok((await page.goto(`${origin}/${id}`)).ok());
        const copy = copyButton(id);
        if (outDir) await page.screenshot({ path: path.join(outDir, `${colorScheme}.png`) });
        await setClipboard();
        await copy.tap();
        await status.filter({ hasText: /^Copied$/ }).waitFor();
        assert.equal(await readClipboard(), id);
        if (outDir) await page.screenshot({ path: path.join(outDir, `${colorScheme}-copied.png`) });

        for (const key of ["Enter", "Space"]) {
            await page.reload();
            await setClipboard();
            await copy.press(key);
            await status.filter({ hasText: /^Copied$/ }).waitFor();
            assert.equal(await readClipboard(), id);
        }

        const title = heading.getByRole("heading", { level: 1 });
        const originalTitle = await title.innerText();
        await title.getByRole("button", { name: "Edit title" }).tap();
        const editor = title.getByRole("textbox", { name: "title" });
        assert.equal(await editor.inputValue(), originalTitle.trim());
        await editor.fill("Unsaved title");
        await editor.press("Escape");
        await editor.waitFor({ state: "detached" });
        assert.equal(await title.innerText(), originalTitle);
        assert.equal(await readClipboard(), id);

        assert.ok((await page.goto(`${origin}/${otherId}`)).ok());
        await copyButton(otherId).tap();
        await status.filter({ hasText: /^Copied$/ }).waitFor();
        assert.equal(await readClipboard(), otherId);

        await page.reload();
        await setClipboard();
        const cdp = await context.newCDPSession(page);
        const { targetInfo: { browserContextId } } = await cdp.send("Target.getTargetInfo");
        await cdp.send("Browser.setPermission", {
            permission: { name: "clipboard-write" }, setting: "denied", origin, browserContextId,
        });
        await copyButton(otherId).tap();
        await status.filter({ hasText: /^Could not copy ticket ID$/ }).waitFor();
        assert.equal(await readClipboard(), "previous clipboard value");
        if (outDir) await page.screenshot({ path: path.join(outDir, `${colorScheme}-denied.png`) });

        console.log(`${colorScheme}: touch, Enter, Space, another ID, denied clipboard access and title editing passed`);
        await context.close();
    }
} finally {
    await browser.close();
}
