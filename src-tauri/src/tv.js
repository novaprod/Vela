// Runs inside the YouTube TV page, before its own code. Nothing here may ever throw.
// The cursor part lives in cursor.js, shared with the web script.
(function () {
  'use strict';
  if (window.top !== window) return;
  var safe = function (run) { return function (e) { try { return run(e); } catch (_) {} }; };

  // TV pages only get 320x180 covers, stretched to half as much again. The large ones exist: use them.
  if (!/(^|\.)youtube\.com$/.test(location.hostname)) return;
  var SMALL = /https:\/\/i\d?\.ytimg\.com\/vi\/([\w-]+)\/hqdefault((?:_custom_\d+)?)\.jpg[^"')\s]*/;
  var known = new Map(); // large address -> true, false or the elements waiting for it
  var queue = [], loading = 0, planned = false;

  var read = function (el) { return el.tagName === 'IMG' ? el.src : el.style ? el.style.backgroundImage : ''; };
  var large = function (text) {
    var m = text && SMALL.exec(text);
    return m && 'https://i.ytimg.com/vi/' + m[1] + '/hq720' + m[2] + '.jpg';
  };
  var swap = function (el, url) {
    var text = read(el);
    // The page reuses its tiles: by now this one may show another video.
    if (large(text) !== url) return;
    if (el.tagName === 'IMG') el.src = url;
    else el.style.backgroundImage = text.replace(SMALL, url);
  };
  var next = safe(function () {
    planned = false;
    while (loading < 6 && queue.length) load(queue.shift());
  });
  var load = function (url) {
    var image = new Image();
    var done = safe(function () {
      image.onload = image.onerror = null;
      loading--;
      var good = image.naturalWidth >= 640, waiting = known.get(url);
      known.set(url, good);
      if (good && Array.isArray(waiting)) waiting.forEach(function (el) { swap(el, url); });
      next();
    });
    loading++;
    image.onload = image.onerror = done;
    image.src = url;
  };
  var look = function (el) {
    var url = large(read(el));
    if (!url) return;
    var state = known.get(url);
    if (state === true) return swap(el, url);
    if (state === false) return;
    if (state) return void (state.indexOf(el) < 0 && state.push(el));
    if (known.size >= 500) known.forEach(function (v, k) { if (known.size >= 400 && !Array.isArray(v)) known.delete(k); });
    known.set(url, [el]);
    queue.push(url);
    if (!planned) planned = !!requestAnimationFrame(next);
  };
  new MutationObserver(safe(function (changes) {
    changes.forEach(function (c) {
      if (c.type === 'attributes') return look(c.target);
      c.addedNodes.forEach(function (n) {
        if (n.nodeType !== 1) return;
        look(n);
        n.querySelectorAll('img, [style*="hqdefault"]').forEach(look);
      });
    });
  })).observe(document, { subtree: true, childList: true, attributes: true, attributeFilter: ['style', 'src'] });
})();
