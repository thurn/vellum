// The join page: a Cloudflare Worker that answers `GET /j` with one static HTML page for
// an invite link such as `https://playvellum.com/j#<code>`. The code is 46 base64url
// characters and stays in the URL fragment, which a browser never sends to a server, so
// this Worker never sees it.
//
// The page loads no outside assets and has no analytics. Its script reads
// `location.hash`, checks the code, tries `vellum://j/<code>` once when the page loads,
// and shows an Open in Vellum link, the code with a Copy button, and steps to download
// and install Vellum from `https://releases.playvellum.com` if it is not installed yet.
//
// It also sends visitors to the download page, which is `index.html` on the releases host.
// That host is an R2 bucket, which serves no index page at `/`, and nothing else answers
// for `playvellum.com`. So `/` on either host is a 302 to the download page, and any other
// path is a 302 to the same path on the releases host, so that `/privacy.html` works on
// both. The route on the releases host matches only `/`. A wider one would make this
// Worker redirect the bucket's files to themselves.
//
// `GET` and `HEAD` are the only methods; any other is 405 with `Allow`. The Worker writes
// no log lines and needs no bindings.

export const CODE_LENGTH = 46;
export const DOWNLOAD_URL = "https://releases.playvellum.com";

export const PAGE = `<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="referrer" content="no-referrer">
<title>Join a game in Vellum</title>
<style>
*,*::before,*::after{box-sizing:border-box}
body{margin:0;min-height:100vh;display:flex;align-items:center;justify-content:center;padding:1.5rem;background:#14161c;color:#e8e6e1;font:16px/1.55 system-ui,-apple-system,BlinkMacSystemFont,"Segoe UI",sans-serif}
main{width:100%;max-width:30rem;text-align:center}
h1{font-size:1.6rem;line-height:1.2;margin:0 0 1.25rem}
h2{font-size:1rem;margin:0 0 .65rem;color:#e8e6e1}
a.open{display:inline-block;padding:.75rem 1.6rem;border-radius:.5rem;background:#c9a24b;color:#14161c;font-weight:600;text-decoration:none}
a.open:hover,a.open:focus-visible{background:#d7b463}
.code-box{margin:1.5rem 0 0;padding:1rem;border-radius:.6rem;background:#1c1f29;border:1px solid #2b3040}
.code-label{margin:0 0 .5rem;font-size:.875rem;color:#a8a59e}
.code-row{display:flex;gap:.5rem;align-items:stretch}
code{flex:1;min-width:0;padding:.55rem .65rem;border-radius:.4rem;background:#14161c;border:1px solid #2b3040;word-break:break-all;font-size:.9rem;text-align:left;user-select:all}
button{flex-shrink:0;padding:.55rem .95rem;border-radius:.4rem;border:1px solid #c9a24b;background:none;color:#c9a24b;font:inherit;font-size:.9rem;font-weight:500;cursor:pointer}
button:hover,button:focus-visible{background:rgba(201,162,75,.12)}
.install{margin:1.5rem 0 0;padding:1.15rem 1.25rem;border-radius:.6rem;background:#1c1f29;border:1px solid #2b3040;text-align:left}
.install ol{margin:0 0 1rem;padding-left:1.25rem;color:#c7c4bc;font-size:.95rem}
.install li+li{margin-top:.4rem}
.install a.download{display:inline-block;padding:.55rem 1.1rem;border-radius:.45rem;border:1px solid #c9a24b;color:#c9a24b;font-size:.95rem;font-weight:500;text-decoration:none}
.install a.download:hover,a.download:focus-visible{background:rgba(201,162,75,.12)}
.install .platforms{margin:.65rem 0 0;font-size:.85rem;color:#8e8b84}
p{color:#a8a59e}
[hidden]{display:none}
</style>
</head>
<body>
<main>
<h1>Join a game in Vellum</h1>
<div id="good" hidden>
<a id="open" class="open" href="#">Open in Vellum</a>
<section class="code-box" aria-label="Invite code">
<p class="code-label">Or paste this code on Vellum's Multiplayer screen:</p>
<div class="code-row">
<code id="code"></code>
<button id="copy" type="button">Copy</button>
</div>
</section>
<section class="install" aria-labelledby="install-heading">
<h2 id="install-heading">Don't have Vellum yet?</h2>
<ol>
<li>Download and run the installer for your device.</li>
<li>Open Vellum once installation finishes.</li>
<li>Return to this page and select <strong>Open in Vellum</strong>, or paste the code above on the <strong>Multiplayer</strong> screen.</li>
</ol>
<a id="download" class="download" href="${DOWNLOAD_URL}" target="_blank" rel="noopener noreferrer">Download Vellum</a>
<p class="platforms">Available for macOS, Windows, Linux, and iOS/iPadOS.</p>
</section>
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
  if (request.method !== "GET" && request.method !== "HEAD") {
    return new Response("method not allowed", { status: 405, headers: { Allow: "GET, HEAD" } });
  }
  if (url.pathname !== "/j") {
    const path = url.pathname === "/" ? "/index.html" : url.pathname;
    return new Response(null, {
      status: 302,
      headers: { Location: DOWNLOAD_URL + path + url.search, "Cache-Control": "public, max-age=300" },
    });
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
