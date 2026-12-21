// Runs inside Twitch, after web.js. Twitch has no TV page a PC may reach, so
// its desktop page becomes one: rows of tiles, A opens, B goes back, and the
// chat of a channel page hides, so the player fills the screen. Nothing here
// may ever throw.
(function () {
  'use strict';
  if (window.top !== window || !window.velaTV) return;
  if (!/(^|\.)twitch\.tv$/.test(location.hostname)) return;
  var safe = function (run) { return function () { try { return run(); } catch (_) {} }; };

  // The chat, found by where it sits, not by names the page may change: a
  // tall column at the right edge, with nothing to watch inside. Hidden, the
  // player grows to fill the screen, the way a TV does.
  var chat = null;
  var look = safe(function () {
    if (chat && chat.isConnected) { chat.style.display = 'none'; return; }
    // Only a channel page: a name of its own, with a big player above.
    if (!/^\/[\w-]{2,25}\/?$/.test(location.pathname)) return;
    var video = document.querySelector('video');
    if (!video || video.getBoundingClientRect().width < innerWidth / 3) return;
    var all = document.querySelectorAll('div, section, aside');
    for (var i = 0; i < all.length; i++) {
      var el = all[i], r = el.getBoundingClientRect();
      if (r.width < innerWidth / 5 || r.width > innerWidth / 2 || r.height < innerHeight / 2) continue;
      if (r.right < innerWidth - 8) continue;
      if (el.querySelector('video') || el.matches('[role="dialog" i], [role="search" i]')) continue;
      chat = el;
      chat.style.display = 'none';
      return;
    }
  });
  // The page builds itself again all the time: keep looking, calmly.
  var soon = 0;
  new MutationObserver(safe(function () {
    clearTimeout(soon);
    soon = setTimeout(look, 300);
  })).observe(document, { subtree: true, childList: true });
  velaTV.step({});
  look();
})();
