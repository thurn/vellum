// Tests of the website and join page Worker (`../worker.mjs`).

import assert from "node:assert/strict";
import { test } from "node:test";
import vm from "node:vm";
import { CODE_LENGTH, handle, PAGE, RELEASES_URL, SITE_URL } from "../worker.mjs";

const BASE = "https://join.example";
const CODE = "A".repeat(20) + "-_" + "b".repeat(24);

function script() {
  return /<script>([\s\S]*)<\/script>/.exec(PAGE)[1];
}

// Runs the page's script against a minimal fake document and returns what it did.
function run(hash) {
  const nodes = {};
  const element = () => ({ hidden: true, href: "#", textContent: "", listeners: {}, addEventListener(n, f) { this.listeners[n] = f; } });
  for (const id of ["good", "bad", "open", "code", "copy"]) nodes[id] = element();
  const written = [];
  const location = { hash, href: "" };
  const context = {
    document: { getElementById: (id) => nodes[id] },
    location,
    navigator: { clipboard: { writeText: (t) => (written.push(t), Promise.resolve()) } },
  };
  vm.runInNewContext(script(), context);
  return { nodes, location, written };
}

test("GET /j is the page, with no outside assets and a download link", async () => {
  const response = await handle(new Request(`${BASE}/j`));
  assert.equal(response.status, 200);
  assert.match(response.headers.get("Content-Type"), /^text\/html/);
  assert.equal(await response.text(), PAGE);
  assert.doesNotMatch(PAGE, /src\s*=\s*"https?:/);
  assert.doesNotMatch(PAGE, /<link|<img|@import|fetch\(|XMLHttpRequest/);
  const externalHrefs = [...PAGE.matchAll(/href\s*=\s*"(https?:[^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(externalHrefs, [SITE_URL]);
});

test("HEAD /j has no body; other methods are 405", async () => {
  const head = await handle(new Request(`${BASE}/j`, { method: "HEAD" }));
  assert.equal(head.status, 200);
  assert.equal(await head.text(), "");
  const post = await handle(new Request(`${BASE}/j`, { method: "POST" }));
  assert.equal(post.status, 405);
  assert.equal(post.headers.get("Allow"), "GET, HEAD");
});

// A bucket with the parts of R2's API that the Worker calls.
function bucket(files) {
  const entry = (key) => {
    if (!(key in files)) return null;
    return {
      httpEtag: '"e1"',
      writeHttpMetadata(headers) {
        headers.set("Content-Type", files[key].type);
        headers.set("Cache-Control", "public, max-age=300");
      },
    };
  };
  return {
    head: async (key) => entry(key),
    async get(key, { onlyIf }) {
      const object = entry(key);
      if (object && onlyIf.get("If-None-Match") !== object.httpEtag) object.body = files[key].text;
      return object;
    },
  };
}

const env = {
  SITE: bucket({
    "index.html": { type: "text/html; charset=utf-8", text: "download page" },
    "releases.html": { type: "text/html; charset=utf-8", text: "all releases" },
    "releases.json": { type: "application/json", text: "{}" },
    "installers/macos-arm64/latest.json": { type: "application/json", text: "[]" },
  }),
};

test("www serves the site's files itself", async () => {
  for (const [path, type, text] of [
    ["/", "text/html; charset=utf-8", "download page"],
    ["/?a=b", "text/html; charset=utf-8", "download page"],
    ["/index.html", "text/html; charset=utf-8", "download page"],
    ["/releases.html", "text/html; charset=utf-8", "all releases"],
    ["/releases", "text/html; charset=utf-8", "all releases"],
    ["/releases.json", "application/json", "{}"],
    ["/installers/macos-arm64/latest.json", "application/json", "[]"],
  ]) {
    const response = await handle(new Request(SITE_URL + path), env);
    assert.equal(response.status, 200, path);
    assert.equal(response.headers.get("Content-Type"), type);
    assert.equal(response.headers.get("Cache-Control"), "public, max-age=300");
    assert.equal(await response.text(), text);
  }
});

test("a HEAD request has no body, a current copy is 304 and a missing file is 404", async () => {
  const head = await handle(new Request(`${SITE_URL}/`, { method: "HEAD" }), env);
  assert.equal(head.status, 200);
  assert.equal(await head.text(), "");
  const cached = await handle(new Request(`${SITE_URL}/`, { headers: { "If-None-Match": '"e1"' } }), env);
  assert.equal(cached.status, 304);
  for (const path of ["/missing.html", "/missing", "/files/abc", "//evil.example/"]) {
    assert.equal((await handle(new Request(SITE_URL + path), env)).status, 404, path);
  }
});

test("installers come from the releases host, and other hosts redirect to www", async () => {
  for (const [from, status, to] of [
    [`${SITE_URL}/download/Vellum.dmg`, 302, `${RELEASES_URL}/download/Vellum.dmg`],
    [`${SITE_URL}/installers/ios-arm64/a/1/V.ipa`, 302, `${RELEASES_URL}/installers/ios-arm64/a/1/V.ipa`],
    ["https://playvellum.com/", 301, `${SITE_URL}/`],
    ["https://playvellum.com/privacy.html?a=b", 301, `${SITE_URL}/privacy.html?a=b`],
    ["https://playvellum.com//evil.example/", 301, `${SITE_URL}//evil.example/`],
    ["https://releases.playvellum.com/", 301, `${SITE_URL}/`],
    ["https://releases.playvellum.com/index.html", 301, `${SITE_URL}/`],
    ["http://www.playvellum.com/releases.html", 301, `${SITE_URL}/releases.html`],
  ]) {
    const response = await handle(new Request(from), env);
    assert.equal(response.status, status, from);
    assert.equal(response.headers.get("Location"), to);
  }
});

test("an invite link on playvellum.com is answered without a redirect", async () => {
  assert.equal((await handle(new Request("https://playvellum.com/j"), env)).status, 200);
});

test("a valid code shows the link and the code, and tries the link once", () => {
  assert.equal(CODE.length, CODE_LENGTH);
  const { nodes, location, written } = run(`#${CODE}`);
  assert.equal(nodes.good.hidden, false);
  assert.equal(nodes.bad.hidden, true);
  assert.equal(nodes.open.href, `vellum://j/${CODE}`);
  assert.equal(nodes.code.textContent, CODE);
  assert.equal(location.href, `vellum://j/${CODE}`);
  nodes.copy.listeners.click.call(nodes.copy);
  assert.deepEqual(written, [CODE]);
});

test("a missing, short, long or odd code shows the error and opens nothing", () => {
  for (const hash of ["", "#", `#${CODE.slice(1)}`, `#${CODE}A`, `#${CODE.slice(1)}+`, `#${CODE.slice(1)}/`]) {
    const { nodes, location } = run(hash);
    assert.equal(nodes.bad.hidden, false, hash);
    assert.equal(nodes.good.hidden, true, hash);
    assert.equal(location.href, "", hash);
  }
});
