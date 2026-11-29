"use strict";
(function () {
  var root = document.documentElement;
  var framed;
  try { framed = window.self !== window.top; } catch (e) { framed = true; }
  if (!framed) return;
  root.classList.add("embedded");
  var host = null;
  try { host = window.parent.document.documentElement; } catch (e) { host = null; }
  // The page's own tokens taken from the host's, so a drawing has the host's canvas, surfaces,
  // lines, text and fonts; the colours of the data (the series, the accent) stay the drawing's.
  var tokens = [
    ["--plane", "--b10x-color-canvas"],
    ["--surface", "--b10x-color-surface"],
    ["--surface-2", "--b10x-color-surface-muted"],
    ["--ring", "--b10x-color-hairline"],
    ["--grid", "--b10x-color-hairline"],
    ["--ink", "--b10x-color-text"],
    ["--ink-2", "--b10x-color-text"],
    ["--muted", "--b10x-color-muted"],
    ["--mono", "--b10x-font-mono"]
  ];
  function palette() {
    var cs = window.getComputedStyle(host);
    for (var i = 0; i < tokens.length; i++) {
      var v = cs.getPropertyValue(tokens[i][1]).trim();
      if (v) root.style.setProperty(tokens[i][0], v);
      else root.style.removeProperty(tokens[i][0]);
    }
    var body = host.ownerDocument.body;
    if (body) root.style.setProperty("--font", window.getComputedStyle(body).fontFamily);
  }
  function follow() {
    var t = host && host.getAttribute("data-theme");
    if (t === "light" || t === "dark") root.setAttribute("data-theme", t);
    else root.removeAttribute("data-theme");
    palette();
  }
  if (host) {
    root.classList.add("followed");
    follow();
    new MutationObserver(follow).observe(host, {attributes: true, attributeFilter: ["data-theme"]});
  }
  var sent = -1;
  function post() {
    if (!document.body) return;
    var h = Math.ceil(document.body.getBoundingClientRect().height);
    if (h === sent) return;
    sent = h;
    window.parent.postMessage({type: "cloudspec-drawing-height", height: h}, "*");
  }
  document.addEventListener("DOMContentLoaded", function () {
    post();
    if (typeof ResizeObserver !== "undefined") new ResizeObserver(post).observe(document.body);
  });
  window.addEventListener("load", post);
  window.addEventListener("message", function (e) {
    if (e.source === window.parent && e.data && e.data.type === "cloudspec-drawing-ask") { sent = -1; post(); }
  });
})();
