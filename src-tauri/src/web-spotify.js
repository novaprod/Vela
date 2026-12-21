// Runs inside Spotify, after web.js. Spotify has no TV page a PC may reach,
// so its desktop page becomes one: rows of tiles, A opens, B goes back.
// Nothing here may ever throw.
(function () {
  'use strict';
  if (window.top !== window || !window.velaTV) return;
  if (!/(^|\.)spotify\.com$/.test(location.hostname)) return;
  velaTV.step({
    // The bar at the bottom keeps the music: walking down out of the last row
    // reaches its buttons, and A on the play one pauses.
  });
})();
