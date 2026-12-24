"use strict";

// Explains Microsoft Defender's SmartScreen warning when a visitor starts a Windows download. The
// listener is on the document because page.js and releases.js set the installer links after loading.
// The link's own action is left alone, so the download starts behind the dialog.
(function () {
  var dialog = document.getElementById("windows-notice");

  document.addEventListener("click", function (event) {
    var link = event.target.closest("a[href]");
    if (link && /\.exe$/i.test(link.pathname) && !dialog.open) {
      dialog.showModal();
    }
  });
})();
