// Runs inside Netflix, after web.js. Netflix has no TV page a PC may reach,
// so its desktop page becomes one: rows of tiles, A opens, B goes back, and
// the player keeps its own keys. Nothing here may ever throw.
(function () {
  'use strict';
  if (window.top !== window || !window.velaTV) return;
  if (!/(^|\.)netflix\.com$/.test(location.hostname)) return;
  velaTV.step({
    // The player is an address of its own: while it is on, the page knows the
    // arrows (they seek ten seconds), and A pauses.
    player: function () { return /^\/watch\//.test(location.pathname); },
    play: function () {
      var video = document.querySelector('video');
      if (!video) return false;
      // The player's own buttons follow its video element, so they stay in step.
      if (video.paused) {
        var go = video.play();
        if (go && go.catch) go.catch(function () {});
      } else {
        video.pause();
      }
      return true;
    },
    // B goes back in history: that leaves the player, whose address is its
    // own, and closes a title page the same way, one step at a time.
  });
})();
