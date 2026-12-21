// Run against an isolated Ignite preview:
// node ignite/crates/ignite_hub/tests/dashboard-bugreport.mjs http://127.0.0.1:<port> <project> [screenshot-dir]
// Set PLAYWRIGHT_MODULE to the installed Playwright entry point if needed.
import assert from "node:assert/strict";
import fs from "node:fs";
import path from "node:path";

const { chromium } = await import(process.env.PLAYWRIGHT_MODULE ?? "playwright");

const [origin, project, outDir] = process.argv.slice(2);
assert.match(origin ?? "", /^http:\/\/127\.0\.0\.1:\d+$/);
assert.ok(project, "Pass the preview's project slug");

const AUTH_HEADERS = {
    "Tailscale-User-Login": "dashboard-test@example.com",
};

const browser = await chromium.launch({ channel: "chrome" });
try {
    // 1. Desktop flow: Ctrl+B -> drag select -> Enter to submit -> Saved -> verify /reports + PNGs
    {
        const context = await browser.newContext({
            viewport: { width: 1280, height: 720 },
            deviceScaleFactor: 2,
            colorScheme: "dark",
            extraHTTPHeaders: AUTH_HEADERS,
        });
        const page = await context.newPage();
        await page.goto(`${origin}/`, { waitUntil: "load" });

        // Trigger via Ctrl+B.
        await page.keyboard.press("Control+b");
        await page.locator('.c-bug-overlay[data-stage="select"]').waitFor({ state: "visible" });
        assert.equal(await page.locator(".c-bug-hint").innerText(), "Drag to select");
        assert.equal(await page.locator("[data-bug-whole]").isVisible(), true);
        assert.equal(await page.locator(".c-bug-panel").isVisible(), false);
        assert.equal(await page.locator(".c-bug-saved").isVisible(), false);
        if (outDir) await page.screenshot({ path: path.join(outDir, "1-select-desktop.png") });

        // Drag a region on the page.
        await page.mouse.move(120, 120);
        await page.mouse.down();
        await page.mouse.move(540, 340, { steps: 8 });
        await page.mouse.up();

        await page.locator('.c-bug-overlay[data-stage="describe"]').waitFor({ state: "visible" });
        assert.equal(await page.locator(".c-bug-hint").isVisible(), false);
        assert.equal(await page.locator("[data-bug-whole]").isVisible(), false);
        assert.equal(await page.locator(".c-bug-saved").isVisible(), false);
        const textarea = page.locator(".c-bug-input");
        await textarea.waitFor({ state: "visible" });
        assert.equal(await page.locator(".c-bug-submit").isDisabled(), true);

        await textarea.fill("Desktop drag report from Playwright\nSecond line of details");
        assert.equal(await page.locator(".c-bug-submit").isDisabled(), false);
        if (outDir) await page.screenshot({ path: path.join(outDir, "2-describe-desktop.png") });

        // Submit with Enter.
        const [reportResponse] = await Promise.all([
            page.waitForResponse((res) => res.url().endsWith("/api/reports") && res.request().method() === "POST"),
            textarea.press("Enter"),
        ]);
        assert.equal(reportResponse.status(), 200, await reportResponse.text());
        const created = await reportResponse.json();
        assert.match(created.id, /^B/, `expected B-prefixed id, got ${created.id}`);
        assert.deepEqual(created.attachments, ["screenshot.png", "window.png", "report.json"]);

        await page.locator('.c-bug-overlay[data-stage="saved"]').waitFor({ state: "visible" });
        assert.match(await page.locator(".c-bug-saved").innerText(), new RegExp(`Saved\\s+${created.id}`));
        // Overlay auto-closes after SAVED_MS.
        await page.locator(".c-bug-overlay").waitFor({ state: "detached", timeout: 3000 });

        // Verify attachments and inspect report.json.
        const reportRes = await fetch(`${origin}/${project}/api/tickets/${created.id}/attachments/report.json`);
        assert.equal(reportRes.status, 200);
        const reportData = await reportRes.json();
        assert.equal(reportData.theme, "dark");
        assert.equal(reportData.selection.whole, false);
        assert.equal(reportData.diagnostics.capture_method, "svg");
        assert.ok(Array.isArray(reportData.diagnostics.elements));

        const shotRes = await fetch(`${origin}/${project}/api/tickets/${created.id}/attachments/screenshot.png`);
        assert.equal(shotRes.status, 200);
        const shotBuf = Buffer.from(await shotRes.arrayBuffer());
        assert.ok(shotBuf.length > 1000, `expected non-trivial PNG, got ${shotBuf.length} bytes`);
        if (outDir) fs.writeFileSync(path.join(outDir, "captured-screenshot.png"), shotBuf);

        const winRes = await fetch(`${origin}/${project}/api/tickets/${created.id}/attachments/window.png`);
        assert.equal(winRes.status, 200);
        const winBuf = Buffer.from(await winRes.arrayBuffer());
        assert.ok(winBuf.length > 1000, `expected non-trivial window PNG, got ${winBuf.length} bytes`);
        assert.notDeepEqual(shotBuf, winBuf, "screenshot.png should differ from window.png because of red outline");
        if (outDir) fs.writeFileSync(path.join(outDir, "captured-window.png"), winBuf);

        // Verify it appears in /reports Inbox with Owner + Dashboard chips.
        await page.goto(`${origin}/reports`, { waitUntil: "load" });
        const reportsText = await page.locator("#c-main").innerText();
        assert.match(reportsText, new RegExp(created.id));
        assert.match(reportsText, /Dashboard/);
        assert.match(reportsText, /Desktop drag report from Playwright/);
        if (outDir) await page.screenshot({ path: path.join(outDir, "3-reports-inbox.png") });

        // Test gear menu trigger + Escape cancel.
        await page.locator(".c-settings-button").click();
        await page.locator("[data-bug-report]").click();
        await page.locator('.c-bug-overlay[data-stage="select"]').waitFor({ state: "visible" });
        await page.keyboard.press("Escape");
        await page.locator(".c-bug-overlay").waitFor({ state: "detached", timeout: 2000 });

        await context.close();
        console.log(`desktop Ctrl+B + drag + /reports verified (${created.id}, capture=${reportData.diagnostics.capture_method}, png=${shotBuf.length}B)`);
    }

    // 2. Mobile touch flow: two-finger double tap to open, second two-finger double tap for whole window, submit bottom sheet.
    {
        const context = await browser.newContext({
            viewport: { width: 375, height: 720 },
            deviceScaleFactor: 2,
            hasTouch: true,
            isMobile: true,
            colorScheme: "light",
            extraHTTPHeaders: AUTH_HEADERS,
        });
        const page = await context.newPage();
        await page.goto(`${origin}/`, { waitUntil: "load" });

        async function twoFingerDoubleTap() {
            await page.evaluate(async () => {
                const target = document.body;
                const mk = (id, x, y) => new Touch({ identifier: id, target, clientX: x, clientY: y, pageX: x, pageY: y });
                const fire = (type, touches, changed) =>
                    target.dispatchEvent(new TouchEvent(type, { bubbles: true, cancelable: true, touches, targetTouches: touches, changedTouches: changed }));
                for (let n = 0; n < 2; n++) {
                    const t1 = mk(10 + n * 2, 120, 300);
                    const t2 = mk(11 + n * 2, 240, 310);
                    fire("touchstart", [t1, t2], [t1, t2]);
                    await new Promise((r) => setTimeout(r, 40));
                    fire("touchend", [], [t1, t2]);
                    if (n === 0) await new Promise((r) => setTimeout(r, 80));
                }
            });
        }

        // First two-finger double tap opens select overlay.
        await twoFingerDoubleTap();
        await page.locator('.c-bug-overlay[data-stage="select"]').waitFor({ state: "visible" });

        // Second two-finger double tap chooses whole window -> describe bottom sheet.
        await twoFingerDoubleTap();
        await page.locator('.c-bug-overlay[data-stage="describe"]').waitFor({ state: "visible" });
        if (outDir) await page.screenshot({ path: path.join(outDir, "4-describe-mobile.png") });

        await page.locator(".c-bug-input").fill("Mobile two-finger double tap report");
        const [reportResponse] = await Promise.all([
            page.waitForResponse((res) => res.url().endsWith("/api/reports") && res.request().method() === "POST"),
            page.locator(".c-bug-submit").click(),
        ]);
        assert.equal(reportResponse.status(), 200, await reportResponse.text());
        const created = await reportResponse.json();
        assert.match(created.id, /^B/);
        await page.locator(".c-bug-overlay").waitFor({ state: "detached", timeout: 3000 });

        const reportRes = await fetch(`${origin}/${project}/api/tickets/${created.id}/attachments/report.json`);
        const reportData = await reportRes.json();
        assert.equal(reportData.theme, "light");
        assert.equal(reportData.selection.whole, true);

        await context.close();
        console.log(`mobile two-finger double tap verified (${created.id}, whole=${reportData.selection.whole})`);
    }
} finally {
    await browser.close();
}
