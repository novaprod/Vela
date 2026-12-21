// Shared by the TV and the web script. The page does not know about the
// controller: hide the cursor on a key, show it when the mouse moves.
// Nothing here may ever throw.
(function () {
  'use strict';
  var safe = function (run) { return function (e) { try { return run(e); } catch (_) {} }; };

  safe(function () {
    var sheet = new CSSStyleSheet();
    sheet.replaceSync('* { cursor: none !important; }');
    var list = function () { return Array.prototype.filter.call(document.adoptedStyleSheets, function (s) { return s !== sheet; }); };
    // Set again every time, because the page can replace the whole list.
    var hide = function () { document.adoptedStyleSheets = list().concat(sheet); };
    var last = null;
    hide();
    addEventListener('DOMContentLoaded', safe(hide));
    addEventListener('keydown', safe(hide), true);
    addEventListener('mousemove', safe(function (e) {
      // Vela parks the cursor in this corner.
      if (e.clientX >= innerWidth - 3 && e.clientY >= innerHeight - 3) return;
      var moved = last && (last[0] !== e.screenX || last[1] !== e.screenY);
      last = [e.screenX, e.screenY];
      if (moved) document.adoptedStyleSheets = list();
    }), true);
  })();
})();
