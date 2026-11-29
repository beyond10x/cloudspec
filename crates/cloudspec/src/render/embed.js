"use strict";
(function () {
  var root = document.documentElement;
  var framed;
  try { framed = window.self !== window.top; } catch (e) { framed = true; }
  if (!framed) return;
  root.classList.add("embedded");
  var host = null;
  try { host = window.parent.document.documentElement; } catch (e) { host = null; }
  function follow() {
    var t = host && host.getAttribute("data-theme");
    if (t === "light" || t === "dark") root.setAttribute("data-theme", t);
    else root.removeAttribute("data-theme");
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
