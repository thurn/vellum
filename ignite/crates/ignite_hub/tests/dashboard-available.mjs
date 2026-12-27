// Run with a local preview that has a Needs a person card and either a ready
// ticket or no offered work. Pass the preview origin, populated|empty and an
// optional screenshot directory. PLAYWRIGHT_MODULE may name a local installation.
import assert from "node:assert/strict";
import { mkdir } from "node:fs/promises";
import { join } from "node:path";

const { webkit } = await import(process.env.PLAYWRIGHT_MODULE ?? "playwright");
const [origin, queue, output] = process.argv.slice(2);
assert.match(origin ?? "", /^http:\/\/127\.0\.0\.1:\d+$/);
assert.ok(["populated", "empty"].includes(queue));
if (output) await mkdir(output, { recursive: true });

const browser = await webkit.launch();
try {
    for (const colorScheme of ["dark", "light"]) {
        const page = await browser.newPage({
            viewport: { width: 1180, height: 788 },
            deviceScaleFactor: 2, isMobile: true, hasTouch: true, colorScheme,
            extraHTTPHeaders: { "Tailscale-User-Login": "dashboard-test@example.com" },
        });
        const capture = async (step) => {
            if (output) await page.screenshot({ path: join(output, `${queue}-${colorScheme}-${step}.png`) });
        };
        await page.clock.install();
        await page.goto(origin + "/");
        await capture("tickets");
        const available = page.locator('main p.c-muted a[href="/available"]');
        const url = origin + "/available";
        if (colorScheme === "dark") {
            // The tap shares the request started by touchstart. Keep that request
            // open and advance the browser clock without waiting on the network.
            await page.route(url, () => {}, { times: 1 });
            const request = page.waitForRequest(url);
            await available.tap();
            await request;
            await page.clock.fastForward(16_000);
            const alert = page.getByRole("alert").filter({ hasText: "Try again" });
            await alert.waitFor();
            await capture("stalled");
            assert.equal(page.url(), origin + "/");
            assert.equal(await page.locator(".c-progress-bar.c-loading").count(), 0);
            // Live updates must not stay suspended while the reader decides whether to retry.
            const refresh = page.waitForResponse(origin + "/?fragment=all");
            await page.evaluate(() => document.dispatchEvent(
                new CustomEvent("cirrus:flush", { detail: { resync: true } }),
            ));
            assert.ok((await refresh).ok());
            await alert.getByRole("link", { name: "Try again" }).tap();
        } else {
            await available.tap();
        }
        await page.waitForURL(url);
        await page.locator("#waiting").waitFor();
        assert.match(await page.title(), /^Available ·/);
        const waiting = page.locator("#waiting");
        if (queue === "empty") {
            assert.match(await waiting.innerText(), /No ready ticket is offered\./);
        } else {
            assert.ok(await waiting.locator(".c-card-title a").first().innerText());
        }
        assert.equal(await page.locator(".c-nav-error").count(), 0);
        // The DOM swaps at the start of the crossfade, while Tickets is still visible.
        await page.waitForFunction(() => !document.documentElement.matches(":active-view-transition"));
        await capture("available");
        await page.locator('main p.c-muted a[href="/"]').tap();
        await page.waitForURL(origin + "/");
        const attention = page.locator('.c-toc-link[href="#attention"]');
        await attention.waitFor();
        assert.match(await page.title(), /^Tickets ·/);
        await page.waitForFunction(() => !document.documentElement.matches(":active-view-transition"));
        await attention.tap();
        await page.waitForURL(origin + "/#attention");
        assert.match(await page.locator("#attention").innerText(), /Needs a person/);
        assert.equal(await attention.getAttribute("aria-current"), "location");
        console.log(queue, colorScheme, "Available → Tickets → Needs a person passed");
        await page.close();
    }
} finally {
    await browser.close();
}
