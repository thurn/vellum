// Viewport capture, red-outline annotation, DOM element inspection and recent error capture for
// the in-dashboard bug reporter (`static/bugreport.js`).
(() => {
    "use strict";

    // Red selection outline drawn onto screenshot.png, matching the client's 3 pt red outline.
    const OUTLINE_COLOR = "#ff2828";
    const OUTLINE_PX = 3;
    const MAX_ERRORS = 20;

    // ---- Error capture buffer -----------------------------------------------

    const recentErrors = [];
    function recordError(kind, detail) {
        recentErrors.push({
            at: new Date().toISOString(),
            kind,
            detail: String(detail ?? "").slice(0, 600),
        });
        if (recentErrors.length > MAX_ERRORS) recentErrors.shift();
    }

    addEventListener("error", (event) => {
        const where = event.filename ? ` (${event.filename}:${event.lineno}:${event.colno})` : "";
        recordError("error", `${event.message || "Script error"}${where}`);
    });
    addEventListener("unhandledrejection", (event) => {
        const reason = event.reason;
        recordError("unhandledrejection", reason?.stack || reason?.message || reason);
    });
    const originalConsoleError = console.error;
    console.error = (...args) => {
        try {
            recordError(
                "console.error",
                args.map((arg) => (arg instanceof Error ? arg.message : String(arg))).join(" "),
            );
        } catch {}
        return originalConsoleError.apply(console, args);
    };

    // ---- Environment helpers ------------------------------------------------

    function resolvedTheme() {
        const chosen = document.documentElement.dataset.theme;
        if (chosen === "dark" || chosen === "light") return chosen;
        return matchMedia?.("(prefers-color-scheme: dark)").matches ? "dark" : "light";
    }

    function detectPlatform() {
        const ua = navigator.userAgent || "";
        const os = /iPhone|iPad|iPod/i.test(ua)
            || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1)
            ? "iOS"
            : /Android/i.test(ua)
            ? "Android"
            : /Mac OS X|Macintosh/i.test(ua)
            ? "macOS"
            : /Windows/i.test(ua)
            ? "Windows"
            : /Linux/i.test(ua)
            ? "Linux"
            : "Web";
        const browser = /Edg\//i.test(ua)
            ? "Edge"
            : /Firefox\/|FxiOS\//i.test(ua)
            ? "Firefox"
            : /CriOS\/|Chrome\//i.test(ua)
            ? "Chrome"
            : /Safari\//i.test(ua)
            ? "Safari"
            : "Browser";
        return `${os} · ${browser}`;
    }

    // ---- Viewport screenshot capture ----------------------------------------

    function collectStyles() {
        const chunks = [];
        for (const sheet of document.styleSheets) {
            try {
                for (const rule of sheet.cssRules) chunks.push(rule.cssText);
            } catch {}
        }
        return chunks.join("\n");
    }

    function inlineImageDataUrl(img) {
        try {
            if (!img.complete || img.naturalWidth === 0 || img.naturalHeight === 0) return null;
            const c = document.createElement("canvas");
            c.width = img.naturalWidth;
            c.height = img.naturalHeight;
            c.getContext("2d").drawImage(img, 0, 0);
            return c.toDataURL("image/png");
        } catch {
            return null;
        }
    }

    function syncClonedControls(sourceRoot, cloneRoot) {
        const srcInputs = sourceRoot.querySelectorAll("input, textarea, select");
        const dstInputs = cloneRoot.querySelectorAll("input, textarea, select");
        const count = Math.min(srcInputs.length, dstInputs.length);
        for (let i = 0; i < count; i++) {
            const src = srcInputs[i];
            const dst = dstInputs[i];
            if (src.tagName === "TEXTAREA") {
                dst.textContent = src.value;
            } else if (src.tagName === "SELECT") {
                for (let j = 0; j < src.options.length && j < dst.options.length; j++) {
                    if (src.options[j].selected) dst.options[j].setAttribute("selected", "");
                    else dst.options[j].removeAttribute("selected");
                }
            } else if (src.type === "checkbox" || src.type === "radio") {
                if (src.checked) dst.setAttribute("checked", "");
                else dst.removeAttribute("checked");
            } else {
                dst.setAttribute("value", src.value);
            }
        }

        const srcCanvases = sourceRoot.querySelectorAll("canvas");
        const dstCanvases = cloneRoot.querySelectorAll("canvas");
        for (let i = 0; i < Math.min(srcCanvases.length, dstCanvases.length); i++) {
            try {
                const img = document.createElement("img");
                img.src = srcCanvases[i].toDataURL("image/png");
                img.className = dstCanvases[i].className;
                img.setAttribute("style", dstCanvases[i].getAttribute("style") || "");
                img.width = srcCanvases[i].clientWidth || srcCanvases[i].width;
                img.height = srcCanvases[i].clientHeight || srcCanvases[i].height;
                dstCanvases[i].replaceWith(img);
            } catch {}
        }

        const srcImgs = sourceRoot.querySelectorAll("img");
        const dstImgs = cloneRoot.querySelectorAll("img");
        for (let i = 0; i < Math.min(srcImgs.length, dstImgs.length); i++) {
            const dataUrl = inlineImageDataUrl(srcImgs[i]);
            if (dataUrl) {
                dstImgs[i].setAttribute("src", dataUrl);
                dstImgs[i].removeAttribute("srcset");
            } else {
                dstImgs[i].removeAttribute("src");
                dstImgs[i].removeAttribute("srcset");
            }
        }
    }

    function canvasHasPixels(canvas) {
        try {
            const ctx = canvas.getContext("2d");
            const data = ctx.getImageData(0, 0, Math.min(canvas.width, 64), Math.min(canvas.height, 64)).data;
            for (let i = 3; i < data.length; i += 4) {
                if (data[i] > 0) return true;
            }
            return false;
        } catch {
            return false;
        }
    }

    async function captureViaSvg(width, height, dpr, scrollX, scrollY, theme) {
        const liveHeader = document.getElementById("c-header");
        const headerRect = liveHeader ? liveHeader.getBoundingClientRect() : null;

        const clone = document.documentElement.cloneNode(true);
        syncClonedControls(document.documentElement, clone);

        for (const node of clone.querySelectorAll(
            'script, link[rel="stylesheet"], .c-bug-overlay, .c-progress-bar',
        )) {
            node.remove();
        }
        clone.dataset.theme = theme;
        clone.setAttribute("xmlns", "http://www.w3.org/1999/xhtml");
        clone.style.width = `${width}px`;
        clone.style.height = `${height}px`;
        clone.style.overflow = "hidden";

        const head = clone.querySelector("head") || clone.insertBefore(document.createElement("head"), clone.firstChild);
        const style = document.createElement("style");
        style.textContent = collectStyles()
            + "\nhtml,body{margin:0;padding:0;overflow:hidden;width:100%;height:100%;}"
            + '\nbody{font-family:-apple-system,BlinkMacSystemFont,"SF Pro Text","Helvetica Neue",Arial,sans-serif;}'
            + "\n*{animation:none!important;transition:none!important;}";
        head.append(style);

        const body = clone.querySelector("body");
        if (body) {
            const viewportBox = document.createElement("div");
            viewportBox.setAttribute(
                "style",
                `position:relative;width:${width}px;height:${height}px;overflow:hidden;background:var(--bg);`,
            );
            const scrollLayer = document.createElement("div");
            scrollLayer.setAttribute(
                "style",
                `position:absolute;top:0;left:0;width:${width}px;transform:translate(${-scrollX}px,${-scrollY}px);`,
            );
            const clonedHeader = body.querySelector("#c-header");
            while (body.firstChild) scrollLayer.append(body.firstChild);
            viewportBox.append(scrollLayer);
            if (clonedHeader && headerRect && scrollY > 0) {
                clonedHeader.setAttribute(
                    "style",
                    `position:absolute;top:${headerRect.top}px;left:${headerRect.left}px;width:${headerRect.width}px;z-index:20;`,
                );
                viewportBox.append(clonedHeader);
            }
            body.append(viewportBox);
        }

        const xhtml = new XMLSerializer().serializeToString(clone);
        const svg = `<svg xmlns="http://www.w3.org/2000/svg" width="${width}" height="${height}">`
            + `<foreignObject x="0" y="0" width="100%" height="100%">${xhtml}</foreignObject></svg>`;

        const img = new Image();
        img.decoding = "sync";
        const loaded = new Promise((resolve, reject) => {
            const timer = setTimeout(() => reject(new Error("SVG render timed out")), 2500);
            img.onload = () => { clearTimeout(timer); resolve(); };
            img.onerror = () => { clearTimeout(timer); reject(new Error("SVG render failed")); };
        });
        img.src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(svg)}`;
        await loaded;

        const canvas = document.createElement("canvas");
        canvas.width = Math.max(1, Math.round(width * dpr));
        canvas.height = Math.max(1, Math.round(height * dpr));
        const ctx = canvas.getContext("2d");
        ctx.scale(dpr, dpr);
        ctx.drawImage(img, 0, 0, width, height);
        const dataUrl = canvas.toDataURL("image/png");
        if (!canvasHasPixels(canvas)) throw new Error("SVG render produced blank frame");
        return { canvas, dataUrl, method: "svg" };
    }

    function captureViaCanvas(width, height, dpr) {
        const canvas = document.createElement("canvas");
        canvas.width = Math.max(1, Math.round(width * dpr));
        canvas.height = Math.max(1, Math.round(height * dpr));
        const ctx = canvas.getContext("2d");
        ctx.scale(dpr, dpr);
        const bodyStyle = getComputedStyle(document.body);
        ctx.fillStyle = bodyStyle.backgroundColor || "#fafaf9";
        ctx.fillRect(0, 0, width, height);

        const nodes = document.body.querySelectorAll("*");
        for (const node of nodes) {
            if (node.closest(".c-bug-overlay")) continue;
            const style = getComputedStyle(node);
            if (style.display === "none" || style.visibility === "hidden" || Number(style.opacity) === 0) {
                continue;
            }
            const rect = node.getBoundingClientRect();
            if (rect.width <= 0 || rect.height <= 0 || rect.bottom < 0 || rect.top > height) {
                continue;
            }
            if (style.backgroundColor && style.backgroundColor !== "rgba(0, 0, 0, 0)" && style.backgroundColor !== "transparent") {
                ctx.fillStyle = style.backgroundColor;
                ctx.fillRect(rect.left, rect.top, rect.width, rect.height);
            }
            const bw = parseFloat(style.borderTopWidth) || 0;
            if (bw > 0 && style.borderTopStyle !== "none") {
                ctx.strokeStyle = style.borderTopColor;
                ctx.lineWidth = bw;
                ctx.strokeRect(rect.left, rect.top, rect.width, rect.height);
            }
            for (const child of node.childNodes) {
                if (child.nodeType !== Node.TEXT_NODE) continue;
                const text = child.textContent?.replace(/\s+/g, " ").trim();
                if (!text) continue;
                const range = document.createRange();
                range.selectNodeContents(child);
                const tRect = range.getBoundingClientRect();
                if (tRect.width <= 0 || tRect.height <= 0 || tRect.bottom < 0 || tRect.top > height) continue;
                ctx.fillStyle = style.color || "#1c1c1e";
                ctx.font = `${style.fontWeight} ${style.fontSize} ${style.fontFamily}`;
                ctx.textBaseline = "top";
                ctx.fillText(text, tRect.left, tRect.top, Math.max(tRect.width + 8, 24));
            }
        }
        return { canvas, dataUrl: canvas.toDataURL("image/png"), method: "canvas" };
    }

    async function captureViewport() {
        const width = Math.max(1, window.innerWidth);
        const height = Math.max(1, window.innerHeight);
        const dpr = Math.min(window.devicePixelRatio || 1, 2);
        const scrollX = Math.round(window.scrollX);
        const scrollY = Math.round(window.scrollY);
        const theme = resolvedTheme();
        let captureError = null;

        try {
            const shot = await captureViaSvg(width, height, dpr, scrollX, scrollY, theme);
            return { ...shot, width, height, dpr, scrollX, scrollY, theme, captureError };
        } catch (err) {
            captureError = String(err?.message || err);
        }
        try {
            const shot = captureViaCanvas(width, height, dpr);
            return { ...shot, width, height, dpr, scrollX, scrollY, theme, captureError };
        } catch (err) {
            captureError = `${captureError}; fallback: ${String(err?.message || err)}`;
            return {
                canvas: null,
                dataUrl: null,
                method: "none",
                width,
                height,
                dpr,
                scrollX,
                scrollY,
                theme,
                captureError,
            };
        }
    }

    function renderAnnotatedPng(capture, selection) {
        if (!capture?.canvas) return null;
        const out = document.createElement("canvas");
        out.width = capture.canvas.width;
        out.height = capture.canvas.height;
        const ctx = out.getContext("2d");
        ctx.drawImage(capture.canvas, 0, 0);
        const dpr = capture.dpr || 1;
        const lw = OUTLINE_PX * dpr;
        ctx.strokeStyle = OUTLINE_COLOR;
        ctx.lineWidth = lw;
        if (selection.whole) {
            const inset = lw / 2;
            ctx.strokeRect(inset, inset, out.width - lw, out.height - lw);
        } else {
            ctx.strokeRect(
                selection.x * dpr,
                selection.y * dpr,
                Math.max(1, selection.width) * dpr,
                Math.max(1, selection.height) * dpr,
            );
        }
        return out.toDataURL("image/png");
    }

    function inspectElements(selection, overlayNode) {
        const prev = overlayNode ? overlayNode.style.pointerEvents : "";
        if (overlayNode) overlayNode.style.pointerEvents = "none";
        try {
            const cx = selection.whole
                ? window.innerWidth / 2
                : selection.x + selection.width / 2;
            const cy = selection.whole
                ? window.innerHeight / 2
                : selection.y + selection.height / 2;
            const hit = document.elementsFromPoint(
                Math.min(Math.max(0, cx), window.innerWidth - 1),
                Math.min(Math.max(0, cy), window.innerHeight - 1),
            );
            const items = [];
            for (const node of hit) {
                if (node === document.documentElement || node === document.body) continue;
                if (node.closest?.(".c-bug-overlay")) continue;
                const r = node.getBoundingClientRect();
                items.push({
                    tag: node.tagName.toLowerCase(),
                    id: node.id || null,
                    class: typeof node.className === "string" && node.className.trim()
                        ? node.className.trim()
                        : null,
                    href: node.getAttribute?.("href") || null,
                    text: (node.textContent || "").replace(/\s+/g, " ").trim().slice(0, 120) || null,
                    rect: {
                        x: Math.round(r.left),
                        y: Math.round(r.top),
                        width: Math.round(r.width),
                        height: Math.round(r.height),
                    },
                });
                if (items.length >= 6) break;
            }
            return items;
        } finally {
            if (overlayNode) overlayNode.style.pointerEvents = prev;
        }
    }

    globalThis[Symbol.for("cirrus.bugCapture")] = {
        captureViewport,
        renderAnnotatedPng,
        inspectElements,
        detectPlatform,
        errors: () => recentErrors.slice(),
    };
})();
