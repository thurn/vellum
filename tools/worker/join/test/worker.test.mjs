// Tests of the join page Worker (`../worker.mjs`).

import assert from "node:assert/strict";
import { test } from "node:test";
import vm from "node:vm";
import { CODE_LENGTH, DOWNLOAD_URL, handle, PAGE } from "../worker.mjs";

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
  const response = handle(new Request(`${BASE}/j`));
  assert.equal(response.status, 200);
  assert.match(response.headers.get("Content-Type"), /^text\/html/);
  assert.equal(await response.text(), PAGE);
  assert.doesNotMatch(PAGE, /src\s*=\s*"https?:/);
  assert.doesNotMatch(PAGE, /<link|<img|@import|fetch\(|XMLHttpRequest/);
  const externalHrefs = [...PAGE.matchAll(/href\s*=\s*"(https?:[^"]+)"/g)].map((m) => m[1]);
  assert.deepEqual(externalHrefs, [DOWNLOAD_URL]);
});

test("HEAD /j has no body; other methods are 405", async () => {
  const head = handle(new Request(`${BASE}/j`, { method: "HEAD" }));
  assert.equal(head.status, 200);
  assert.equal(await head.text(), "");
  const post = handle(new Request(`${BASE}/j`, { method: "POST" }));
  assert.equal(post.status, 405);
  assert.equal(post.headers.get("Allow"), "GET, HEAD");
});

test("other paths redirect to the releases host, and / to its download page", () => {
  for (const [from, to] of [
    ["https://playvellum.com/", "/index.html"],
    ["https://playvellum.com/?a=b", "/index.html?a=b"],
    ["https://releases.playvellum.com/", "/index.html"],
    ["https://playvellum.com/privacy.html", "/privacy.html"],
    ["https://playvellum.com//evil.example/", "//evil.example/"],
  ]) {
    const response = handle(new Request(from));
    assert.equal(response.status, 302, from);
    assert.equal(response.headers.get("Location"), DOWNLOAD_URL + to);
  }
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
