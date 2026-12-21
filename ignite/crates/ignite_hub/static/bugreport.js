// In-dashboard bug reporting flow matching the client's capture -> select -> describe -> saved
// sequence. Enabled only on private authenticated pages (`meta[name="cirrus-bug-report"]`).
//
// Triggers:
// - Keyboard: Ctrl+B or Cmd+B (plus Shift variants);
// - Touch: two-finger double tap (matching the client's together/tap/double/slop recognizer);
// - Menu: the "Report bug" button inside the header's settings menu.
//
// While open, the overlay carries `.c-editing` so cirrus.js pauses live feed DOM swaps until the
// overlay closes and dispatches `cirrus:flush`.
(() => {
    "use strict";

    // Two-finger double-tap timing and movement thresholds (milliseconds and CSS pixels).
    const TOGETHER_MS = 150;
    const TAP_MS = 300;
    const DOUBLE_MS = 350;
    const SLOP_PX = 20;
    // A pointer drag smaller than this on both axes selects the whole window.
    const CLICK_PX = 12;
    // How long the "Saved" confirmation stays on screen before closing.
    const SAVED_MS = 900;

    const capture = globalThis[Symbol.for("cirrus.bugCapture")];
    const enabled = () =>
        document.querySelector('meta[name="cirrus-bug-report"]')?.content === "1";
    const rootUrl = () =>
        new URL(document.querySelector('meta[name="cirrus-root"]')?.content || "/", location.href);

    function makeRequestKey() {
        if (crypto?.randomUUID) return `dashboard-report:${crypto.randomUUID()}`;
        return `dashboard-report:${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
    }

    function el(tag, props = {}, children = []) {
        const node = Object.assign(document.createElement(tag), props);
        node.append(...children);
        return node;
    }

    // ---- Overlay state machine ----------------------------------------------

    let state = null;

    function wholeSelection() {
        return {
            x: 0,
            y: 0,
            width: Math.max(1, window.innerWidth),
            height: Math.max(1, window.innerHeight),
            whole: true,
        };
    }

    function clampRect(x1, y1, x2, y2) {
        const vw = Math.max(1, window.innerWidth);
        const vh = Math.max(1, window.innerHeight);
        const left = Math.max(0, Math.min(vw, Math.min(x1, x2)));
        const top = Math.max(0, Math.min(vh, Math.min(y1, y2)));
        const right = Math.max(0, Math.min(vw, Math.max(x1, x2)));
        const bottom = Math.max(0, Math.min(vh, Math.max(y1, y2)));
        return { x: left, y: top, width: right - left, height: bottom - top, whole: false };
    }

    function applyShade(overlay, rect) {
        const top = overlay.querySelector(".c-bug-shade-top");
        const bottom = overlay.querySelector(".c-bug-shade-bottom");
        const left = overlay.querySelector(".c-bug-shade-left");
        const right = overlay.querySelector(".c-bug-shade-right");
        const frame = overlay.querySelector(".c-bug-frame");
        if (!rect) {
            top.style.cssText = "inset:0;";
            bottom.style.cssText = "display:none;";
            left.style.cssText = "display:none;";
            right.style.cssText = "display:none;";
            frame.hidden = true;
            return;
        }
        const vw = Math.max(1, window.innerWidth);
        const x = Math.round(rect.x);
        const y = Math.round(rect.y);
        const w = Math.round(rect.width);
        const h = Math.round(rect.height);
        top.style.cssText = `top:0;left:0;right:0;height:${y}px;`;
        bottom.style.cssText = `top:${y + h}px;left:0;right:0;bottom:0;`;
        left.style.cssText = `top:${y}px;left:0;width:${x}px;height:${h}px;`;
        right.style.cssText = `top:${y}px;left:${x + w}px;width:${Math.max(0, vw - x - w)}px;height:${h}px;`;
        frame.hidden = false;
        frame.style.cssText = rect.whole
            ? "top:0;left:0;right:0;bottom:0;"
            : `top:${y}px;left:${x}px;width:${w}px;height:${h}px;`;
    }

    function updateSheetViewport() {
        if (!state?.panel || state.stage !== "describe") return;
        const vv = window.visualViewport;
        if (!vv || window.innerWidth > 640) {
            state.panel.style.removeProperty("--c-bug-kb");
            return;
        }
        const kb = Math.max(0, window.innerHeight - vv.height - vv.offsetTop);
        state.panel.style.setProperty("--c-bug-kb", `${Math.round(kb)}px`);
    }

    function close() {
        if (!state) return;
        if (state.closeTimer) clearTimeout(state.closeTimer);
        if (state.vvHandler && window.visualViewport) {
            window.visualViewport.removeEventListener("resize", state.vvHandler);
            window.visualViewport.removeEventListener("scroll", state.vvHandler);
        }
        state.overlay.remove();
        state = null;
        document.dispatchEvent(new CustomEvent("cirrus:flush", { detail: { resync: false } }));
    }

    function cancelDrag() {
        if (!state || state.stage !== "select" || !state.drag) return;
        state.drag = null;
        state.overlay.dataset.dragging = "0";
        state.hint.hidden = false;
        applyShade(state.overlay, null);
    }

    function chooseRegion(region) {
        if (!state) return;
        state.stage = "describe";
        state.drag = null;
        state.selection = region;
        state.overlay.dataset.stage = "describe";
        state.overlay.dataset.dragging = "0";
        state.hint.hidden = true;
        state.wholeBtn.hidden = true;
        applyShade(state.overlay, region);
        state.panel.hidden = false;
        updateSheetViewport();
        state.textarea.focus();
    }

    function chooseWholeWindow() {
        chooseRegion(wholeSelection());
    }

    async function submit() {
        if (!state || state.stage !== "describe" || state.saving) return;
        const description = state.textarea.value.trim();
        if (!description) return;

        state.saving = true;
        state.errorEl.textContent = "";
        state.errorEl.hidden = true;
        state.submitBtn.disabled = true;
        state.submitBtn.textContent = "Saving...";
        state.textarea.disabled = true;

        try {
            const shot = await state.capturePromise;
            const windowPng = shot?.dataUrl || null;
            const screenshotPng = capture.renderAnnotatedPng(shot, state.selection);
            const elements = capture.inspectElements(state.selection, state.overlay);
            const endpoint = new URL("api/reports", rootUrl()).toString();
            const payload = {
                description,
                url: `${location.pathname}${location.search}${location.hash}`,
                page_title: document.title,
                platform: capture.detectPlatform(),
                user_agent: navigator.userAgent,
                viewport: { width: shot.width, height: shot.height, dpr: shot.dpr },
                scroll: { x: shot.scrollX, y: shot.scrollY },
                theme: shot.theme,
                selection: state.selection,
                request_key: state.requestKey,
                diagnostics: {
                    theme_setting: document.documentElement.dataset.theme || "auto",
                    feed_seq: document.getElementById("c-main")?.dataset.feedSeq || null,
                    capture_method: shot.method,
                    capture_error: shot.captureError,
                    elements,
                    errors: capture.errors(),
                },
                window_png: windowPng,
                screenshot_png: screenshotPng,
            };

            let response;
            try {
                response = await fetch(endpoint, {
                    method: "POST",
                    headers: {
                        "Content-Type": "application/json",
                        "X-Ignite-Dashboard": "1",
                    },
                    body: JSON.stringify(payload),
                    credentials: "same-origin",
                    cache: "no-store",
                });
            } catch {
                throw new Error("The hub could not be reached.");
            }
            let data = null;
            try {
                data = await response.json();
            } catch {}
            if (response.status === 401) {
                throw new Error("Bug reporting works only on the private dashboard, through Tailscale.");
            }
            if (!response.ok) {
                throw new Error(data?.error || `The hub answered ${response.status}.`);
            }

            if (!state) return;
            state.stage = "saved";
            state.saving = false;
            state.overlay.dataset.stage = "saved";
            state.panel.hidden = true;
            state.savedId.textContent = data?.id || "";
            state.savedEl.hidden = false;
            state.closeTimer = setTimeout(close, SAVED_MS);
        } catch (err) {
            if (!state) return;
            state.saving = false;
            state.textarea.disabled = false;
            state.submitBtn.textContent = "Submit";
            state.submitBtn.disabled = !state.textarea.value.trim();
            state.errorEl.textContent = err?.message || "Could not save report.";
            state.errorEl.hidden = false;
            state.textarea.focus();
        }
    }

    function wirePanelDrag(panel, handle) {
        let drag = null;
        handle.addEventListener("pointerdown", (e) => {
            if (window.innerWidth <= 640) return;
            if (e.button !== 0 || e.target.closest("button, textarea, input")) return;
            const rect = panel.getBoundingClientRect();
            drag = {
                pointerId: e.pointerId,
                dx: e.clientX - rect.left,
                dy: e.clientY - rect.top,
                width: rect.width,
                height: rect.height,
            };
            handle.setPointerCapture(e.pointerId);
            e.preventDefault();
        });
        handle.addEventListener("pointermove", (e) => {
            if (!drag || e.pointerId !== drag.pointerId) return;
            const left = Math.max(8, Math.min(window.innerWidth - drag.width - 8, e.clientX - drag.dx));
            const top = Math.max(8, Math.min(window.innerHeight - drag.height - 8, e.clientY - drag.dy));
            panel.style.left = `${Math.round(left)}px`;
            panel.style.top = `${Math.round(top)}px`;
            panel.style.transform = "none";
        });
        const stop = (e) => {
            if (drag && e.pointerId === drag.pointerId) drag = null;
        };
        handle.addEventListener("pointerup", stop);
        handle.addEventListener("pointercancel", stop);
    }

    function wholeWindowIcon() {
        const svg = document.createElementNS("http://www.w3.org/2000/svg", "svg");
        svg.setAttribute("viewBox", "0 0 20 20");
        svg.setAttribute("width", "16");
        svg.setAttribute("height", "16");
        svg.setAttribute("aria-hidden", "true");
        svg.setAttribute("fill", "none");
        svg.setAttribute("stroke", "currentColor");
        svg.setAttribute("stroke-width", "1.7");
        svg.setAttribute("stroke-linecap", "round");
        svg.setAttribute("stroke-linejoin", "round");
        const path = document.createElementNS("http://www.w3.org/2000/svg", "path");
        path.setAttribute("d", "M3 7V4.5A1.5 1.5 0 0 1 4.5 3H7M13 3h2.5A1.5 1.5 0 0 1 17 4.5V7M17 13v2.5a1.5 1.5 0 0 1-1.5 1.5H13M7 17H4.5A1.5 1.5 0 0 1 3 15.5V13");
        svg.append(path);
        return svg;
    }

    function open() {
        if (!enabled() || !capture || state) return;

        // Start capturing the clean page immediately before mounting the overlay.
        const capturePromise = capture.captureViewport();

        const wholeBtn = el("button", {
            type: "button",
            className: "c-bug-tool",
            title: "Whole window (Enter)",
        }, [wholeWindowIcon()]);
        wholeBtn.setAttribute("aria-label", "Whole window");
        wholeBtn.dataset.bugWhole = "";
        wholeBtn.addEventListener("click", (e) => {
            e.stopPropagation();
            chooseWholeWindow();
        });

        const closeBtn = el("button", {
            type: "button",
            className: "c-bug-tool",
            textContent: "×",
            title: "Close (Esc)",
        });
        closeBtn.setAttribute("aria-label", "Close");
        closeBtn.dataset.bugClose = "";
        closeBtn.addEventListener("click", (e) => {
            e.stopPropagation();
            if (!state?.saving) close();
        });

        const tools = el("div", { className: "c-bug-tools" }, [wholeBtn, closeBtn]);
        const hint = el("div", { className: "c-bug-hint", textContent: "Drag to select" });

        const heading = el("h2", { className: "c-bug-title", textContent: "Report bug" });
        const panelHead = el("div", { className: "c-bug-panel-head" }, [heading]);
        const textarea = el("textarea", {
            className: "c-bug-input",
            placeholder: "What went wrong?",
            rows: 4,
        });
        textarea.setAttribute("aria-label", "Bug description");
        const helper = el("p", {
            className: "c-bug-helper",
            textContent: "Files a pending bug report for triage.",
        });
        const errorEl = el("p", { className: "c-bug-error", hidden: true });
        errorEl.setAttribute("role", "alert");
        const submitBtn = el("button", {
            type: "submit",
            className: "c-bug-submit",
            textContent: "Submit",
            disabled: true,
        });
        textarea.addEventListener("input", () => {
            if (!state?.saving) submitBtn.disabled = !textarea.value.trim();
        });
        const form = el("form", { className: "c-bug-form" }, [
            panelHead,
            textarea,
            helper,
            errorEl,
            el("div", { className: "c-bug-actions" }, [submitBtn]),
        ]);
        form.addEventListener("submit", (e) => {
            e.preventDefault();
            submit();
        });
        const panel = el("div", { className: "c-bug-panel", hidden: true }, [form]);
        panel.setAttribute("role", "dialog");
        panel.setAttribute("aria-modal", "true");
        panel.setAttribute("aria-label", "Report bug");
        wirePanelDrag(panel, panelHead);

        const savedId = el("span", { className: "c-bug-saved-id c-mono" });
        const savedEl = el("div", { className: "c-bug-saved", hidden: true }, [
            el("span", { textContent: "Saved" }),
            savedId,
        ]);
        savedEl.setAttribute("role", "status");

        const overlay = el("div", { className: "c-bug-overlay c-editing" }, [
            el("div", { className: "c-bug-shade c-bug-shade-top" }),
            el("div", { className: "c-bug-shade c-bug-shade-bottom" }),
            el("div", { className: "c-bug-shade c-bug-shade-left" }),
            el("div", { className: "c-bug-shade c-bug-shade-right" }),
            el("div", { className: "c-bug-frame", hidden: true }),
            hint,
            tools,
            panel,
            savedEl,
        ]);
        overlay.dataset.stage = "select";
        overlay.dataset.dragging = "0";
        applyShade(overlay, null);

        overlay.addEventListener("pointerdown", (e) => {
            if (!state || state.stage !== "select") return;
            if (e.button !== 0 || e.target.closest(".c-bug-tools") || state.drag) return;
            state.drag = {
                pointerId: e.pointerId,
                startX: e.clientX,
                startY: e.clientY,
                rect: clampRect(e.clientX, e.clientY, e.clientX, e.clientY),
            };
            overlay.dataset.dragging = "1";
            hint.hidden = true;
            overlay.setPointerCapture(e.pointerId);
            applyShade(overlay, state.drag.rect);
            e.preventDefault();
        });
        overlay.addEventListener("pointermove", (e) => {
            if (!state || state.stage !== "select" || !state.drag) return;
            if (e.pointerId !== state.drag.pointerId) return;
            state.drag.rect = clampRect(state.drag.startX, state.drag.startY, e.clientX, e.clientY);
            applyShade(overlay, state.drag.rect);
        });
        const finishDrag = (e, cancelled) => {
            if (!state || state.stage !== "select" || !state.drag) return;
            if (e.pointerId !== state.drag.pointerId) return;
            const rect = state.drag.rect;
            state.drag = null;
            overlay.dataset.dragging = "0";
            if (cancelled) {
                hint.hidden = false;
                applyShade(overlay, null);
                return;
            }
            if (rect.width < CLICK_PX && rect.height < CLICK_PX) chooseWholeWindow();
            else chooseRegion(rect);
        };
        overlay.addEventListener("pointerup", (e) => finishDrag(e, false));
        overlay.addEventListener("pointercancel", (e) => finishDrag(e, true));

        const vvHandler = () => updateSheetViewport();
        if (window.visualViewport) {
            window.visualViewport.addEventListener("resize", vvHandler);
            window.visualViewport.addEventListener("scroll", vvHandler);
        }

        state = {
            stage: "select",
            saving: false,
            drag: null,
            selection: null,
            requestKey: makeRequestKey(),
            capturePromise,
            overlay,
            hint,
            wholeBtn,
            panel,
            textarea,
            errorEl,
            submitBtn,
            savedEl,
            savedId,
            closeTimer: 0,
            vvHandler,
        };
        document.body.append(overlay);
    }

    // ---- Keyboard shortcuts -------------------------------------------------

    window.addEventListener("keydown", (e) => {
        if (!enabled()) return;
        const key = (e.key || "").toLowerCase();

        if (!state) {
            if ((e.ctrlKey || e.metaKey) && !e.altKey && key === "b" && !e.repeat) {
                e.preventDefault();
                e.stopPropagation();
                open();
            }
            return;
        }
        if (key === "escape") {
            e.preventDefault();
            e.stopPropagation();
            if (!state.saving) close();
            return;
        }
        if (state.stage === "select") {
            if (key === "enter" || key === " ") {
                e.preventDefault();
                e.stopPropagation();
                chooseWholeWindow();
            }
            return;
        }
        if (state.stage === "describe") {
            if ((e.ctrlKey || e.metaKey) && key === "enter") {
                e.preventDefault();
                e.stopPropagation();
                submit();
                return;
            }
            if (
                key === "enter"
                && !e.shiftKey
                && !e.altKey
                && !e.ctrlKey
                && !e.metaKey
                && !e.isComposing
                && document.activeElement === state.textarea
            ) {
                e.preventDefault();
                e.stopPropagation();
                submit();
            }
        }
    }, true);

    // ---- Gear menu trigger --------------------------------------------------

    document.addEventListener("click", (e) => {
        const trigger = e.target.closest?.("[data-bug-report]");
        if (!trigger || !enabled()) return;
        const menu = trigger.closest("details.c-settings");
        if (menu) menu.open = false;
        requestAnimationFrame(() => open());
    });

    // ---- Two-finger double-tap touch recognizer -----------------------------

    const fingers = new Map();
    let tap = null;
    let lastMultiTapEnd = 0;

    window.addEventListener("touchstart", (e) => {
        if (!enabled()) return;
        if (state && state.stage !== "select") return;
        const now = performance.now();
        for (const touch of e.changedTouches) {
            fingers.set(touch.identifier, { x: touch.clientX, y: touch.clientY });
            if (fingers.size === 1) {
                tap = { start: now, multi: false, spoiled: false };
            } else if (fingers.size === 2) {
                if (tap && now - tap.start <= TOGETHER_MS) {
                    tap.multi = true;
                    cancelDrag();
                } else if (tap) {
                    tap.spoiled = true;
                }
            } else if (tap) {
                tap.spoiled = true;
            }
        }
    }, { capture: true, passive: true });

    window.addEventListener("touchmove", (e) => {
        if (!tap) return;
        for (const touch of e.changedTouches) {
            const start = fingers.get(touch.identifier);
            if (start && Math.hypot(touch.clientX - start.x, touch.clientY - start.y) > SLOP_PX) {
                tap.spoiled = true;
            }
        }
    }, { capture: true, passive: true });

    window.addEventListener("touchend", (e) => {
        const now = performance.now();
        for (const touch of e.changedTouches) fingers.delete(touch.identifier);
        if (fingers.size > 0 || e.touches.length > 0) return;
        const finished = tap;
        tap = null;
        if (!finished || finished.spoiled || !finished.multi || now - finished.start > TAP_MS) {
            lastMultiTapEnd = 0;
            return;
        }
        if (lastMultiTapEnd > 0 && finished.start - lastMultiTapEnd <= DOUBLE_MS) {
            lastMultiTapEnd = 0;
            if (!state) open();
            else if (state.stage === "select") chooseWholeWindow();
        } else {
            lastMultiTapEnd = now;
        }
    }, { capture: true, passive: true });

    window.addEventListener("touchcancel", (e) => {
        for (const touch of e.changedTouches) fingers.delete(touch.identifier);
        if (tap) tap.spoiled = true;
        if (fingers.size === 0) {
            tap = null;
            lastMultiTapEnd = 0;
        }
    }, { capture: true, passive: true });
})();
