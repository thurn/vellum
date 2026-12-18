// The join page: a Cloudflare Worker that answers `GET /j` with one static HTML page for
// an invite link such as `https://playvellum.com/j#<code>`. The code is 46 base64url
// characters and stays in the URL fragment, which a browser never sends to a server, so
// this Worker never sees it.
//
// The page loads no outside assets and has no analytics. Its script reads
// `location.hash`, checks the code, tries `vellum://j/<code>` once when the page loads,
// and shows an Open in Vellum link, the code with a Copy button, and a line saying to
// paste the code into Vellum's Multiplayer page.
//
// `GET /j` and `HEAD /j` are 200. Any other method on `/j` is 405 with `Allow`, and any
// other path is 404. The Worker writes no log lines and needs no bindings.

export const CODE_LENGTH = 46;

export const PAGE = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>Join a game in Vellum</title>
<style>
body{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;background:#14161c;color:#e8e6e1;font:16px/1.5 system-ui,sans-serif}
main{max-width:30rem;padding:2rem;text-align:center}
h1{font-size:1.5rem;margin:0 0 1rem}
a.open{display:inline-block;padding:.7rem 1.4rem;border-radius:.5rem;background:#c9a24b;color:#14161c;font-weight:600;text-decoration:none}
code{display:block;margin:1.5rem 0 .75rem;padding:.6rem;border-radius:.4rem;background:#232733;word-break:break-all;font-size:.95rem}
button{padding:.4rem 1rem;border-radius:.4rem;border:1px solid #c9a24b;background:none;color:#c9a24b;font:inherit;cursor:pointer}
p{color:#a8a59e}
[hidden]{display:none}
</style>
</head>
<body>
<main>
<h1>Join a game in Vellum</h1>
<div id="good" hidden>
<a id="open" class="open" href="#">Open in Vellum</a>
<code id="code"></code>
<button id="copy" type="button">Copy</button>
<p>Or paste this code into Vellum's Multiplayer page.</p>
</div>
<p id="bad" hidden>This link has no valid game code. Ask the host to send it again.</p>
</main>
<script>
(function () {
  var code = location.hash.slice(1);
  if (!/^[A-Za-z0-9_-]{${CODE_LENGTH}}$/.test(code)) {
    document.getElementById("bad").hidden = false;
    return;
  }
  var url = "vellum://j/" + code;
  document.getElementById("open").href = url;
  document.getElementById("code").textContent = code;
  document.getElementById("good").hidden = false;
  document.getElementById("copy").addEventListener("click", function () {
    var button = this;
    var done = function () { button.textContent = "Copied"; };
    if (navigator.clipboard && navigator.clipboard.writeText) {
      navigator.clipboard.writeText(code).then(done, function () {});
    }
  });
  location.href = url;
})();
</script>
</body>
</html>
`;

export function handle(request) {
  const url = new URL(request.url);
  if (url.pathname !== "/j") {
    return new Response("not found", { status: 404 });
  }
  if (request.method !== "GET" && request.method !== "HEAD") {
    return new Response("method not allowed", { status: 405, headers: { Allow: "GET, HEAD" } });
  }
  return new Response(request.method === "HEAD" ? null : PAGE, {
    status: 200,
    headers: {
      "Content-Type": "text/html; charset=utf-8",
      "Cache-Control": "public, max-age=300",
      "Referrer-Policy": "no-referrer",
      // The page loads nothing from outside and runs only its own inline script.
      "Content-Security-Policy":
        "default-src 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; base-uri 'none'; form-action 'none'",
      "X-Content-Type-Options": "nosniff",
    },
  });
}

export default {
  fetch(request) {
    return handle(request);
  },
};
