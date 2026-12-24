"use strict";

// Shows a platform's download button only once its `latest.json` names an installer, so a
// platform that has no published release has no button that leads to a missing file. The desktop
// buttons link to addresses under `download/` that stay the same in every release. A `latest.json`
// without a `download` field is from before those existed, so its button links to `installer`.
(function () {
  var links = document.querySelectorAll("a[data-platform]");
  var status = document.getElementById("download-status");
  var iosSources = document.getElementById("ios-sources");
  var pending = links.length;
  var shown = 0;

  function settle() {
    pending -= 1;
    if (pending === 0 && shown === 0 && status) {
      status.textContent = "No downloads are available yet.";
    }
  }

  links.forEach(function (link) {
    var platform = link.getAttribute("data-platform");
    link.hidden = true;
    if (!platform) {
      settle();
      return;
    }
    fetch("installers/" + platform + "/latest.json", { cache: "no-cache" })
      .then(function (response) {
        if (!response.ok) {
          throw new Error("HTTP " + response.status);
        }
        return response.json();
      })
      .then(function (data) {
        if (data && typeof data.installer === "string" && data.installer.length > 0) {
          if (platform === "ios-arm64") {
            // Keep the source link so AltStore can offer future updates.
            iosSources.hidden = false;
          } else {
            link.setAttribute("href", (data.download || data.installer).replace(/^\/+/, ""));
          }
          link.hidden = false;
          shown += 1;
        }
      })
      .catch(function () {})
      .then(settle);
  });
})();
