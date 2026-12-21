// Runs inside web apps that are not made for a controller, before their own code.
// The arrow keys move a highlight to the nearest clickable thing; Enter presses
// it; the mouse keeps working as ever. A site with no TV page of its own may
// ask for a lean-back layer on top of this: the `velaTV` at the end. Nothing
// here may ever throw, and nothing is ever sent anywhere: only this page's own
// elements are read and clicked. Windows runs the script in every frame, and
// each frame walks its own page.
(function () {
  'use strict';
  var safe = function (run) { return function (e) { try { return run(e); } catch (_) {} }; };

  // Everything a keyboard could reach.
  var THINGS = 'a[href], button, input, select, textarea, [role="button" i], [role="link" i], [tabindex]';
  // An open dialog keeps the highlight to itself.
  var DIALOG = 'dialog[open], [role="dialog" i], [role="alertdialog" i], [aria-modal="true" i]';
  // Anything smaller is a stray or a spacer, not something to aim at.
  var MIN = 12;
  // Inputs that take no writing: their arrows are free for the highlight.
  var FLAT = { button: 1, checkbox: 1, radio: 1, file: 1, image: 1, reset: 1, submit: 1, color: 1, hidden: 1 };

  // A field being written in owns the arrows and Enter: the caret, the
  // suggestions under it, the form it submits. Sliders and selects own them too.
  var writing = function (el) {
    if (!el || !el.tagName) return false;
    if (el.tagName === 'TEXTAREA' || el.tagName === 'SELECT' || el.isContentEditable === true) return true;
    return el.tagName === 'INPUT' && !FLAT[el.type.toLowerCase()];
  };

  var alive = function (el) {
    if (!el || !el.isConnected) return false;
    var r = el.getBoundingClientRect();
    return r.width >= MIN && r.height >= MIN;
  };

  // Vela writes true here when its animations are off; the system may ask for calm too.
  var STILL = false;
  var calm = function () {
    return STILL || typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
  };

  // A video playing full screen with no controls of its own takes the keys:
  // the page listens for them and nothing of ours shows there to press.
  var alone = function () {
    var el = document.fullscreenElement;
    if (!el) return false;
    var video = el.tagName === 'VIDEO' ? el : el.querySelector('video');
    return !!video && !video.paused && !video.ended && !video.controls;
  };

  // The highlight lives in a closed shadow root, fixed and sizeless: the page
  // can neither see it nor restyle it, and it takes no space from anything.
  var host = null, box = null, current = null, bold = false, where = document, outside = null, lastDrawn = '';

  var stop = function () {
    current = null;
    bold = false;
    lastDrawn = '';
    if (box) box.style.display = 'none';
  };

  var draw = safe(function () {
    if (!alive(current)) return stop();
    var r = current.getBoundingClientRect();
    if (!host) {
      host = document.createElement('div');
      host.style.cssText = 'all:initial;position:fixed;top:0;left:0;width:0;height:0;z-index:2147483647;pointer-events:none';
      box = document.createElement('div');
      host.attachShadow({ mode: 'closed' }).appendChild(box);
    }
    // A dialog opened with showModal sits above every z-index: only a
    // highlight living inside it is seen there.
    var parent = document.documentElement;
    if (where.tagName === 'DIALOG' && outside !== where) {
      try {
        if (where.isConnected && where.matches(':modal')) parent = where;
      } catch (_) {}
    }
    if (!host.isConnected || host.parentNode !== parent) parent.appendChild(host);
    // A dialog with a transform of its own would drag a fixed child along:
    // once that is seen, the highlight stays on the page for good.
    var spot = host.getBoundingClientRect();
    if (parent !== document.documentElement && (spot.left || spot.top)) {
      outside = where;
      document.documentElement.appendChild(host);
    }
    // A white ring with a dark one around it reads on any background. A tile
    // of a TV row gets a thicker one, so it reads from the couch as well.
    var text =
      'position:fixed;pointer-events:none;z-index:2147483647;display:block;' +
      (bold
        ? 'border:5px solid #fff;border-radius:10px;box-shadow:0 0 0 4px #000d,0 0 16px 5px #000c,inset 0 0 0 2px #000d;'
        : 'border:3px solid #fff;border-radius:6px;box-shadow:0 0 0 3px #000d,inset 0 0 0 2px #000d;') +
      'left:' + (r.left - 4) + 'px;top:' + (r.top - 4) + 'px;width:' + (r.width + 8) + 'px;height:' + (r.height + 8) + 'px' +
      (calm() ? '' : ';transition:left .08s ease-out,top .08s ease-out,width .08s ease-out,height .08s ease-out');
    // Written only when it changes, so the page's watchers are not told forever.
    if (text !== lastDrawn) { box.style.cssText = text; lastDrawn = text; }
  });

  // The clickable things of one page, or of one dialog: shown, not covered, not tiny.
  var things = function (root) {
    var all = root.querySelectorAll(THINGS), list = [];
    for (var i = 0; i < all.length; i++) {
      var el = all[i];
      if (el.disabled) continue;
      var r = el.getBoundingClientRect();
      if (r.width < MIN || r.height < MIN || (r.width >= innerWidth && r.height >= innerHeight)) continue;
      if (typeof el.checkVisibility === 'function' && !el.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })) continue;
      // When the middle is on screen, whatever covers it makes the thing no aim.
      var x = r.left + r.width / 2, y = r.top + r.height / 2;
      if (x >= 0 && x < innerWidth && y >= 0 && y < innerHeight) {
        var top = document.elementFromPoint(x, y);
        if (!top || (top !== el && !el.contains(top))) continue;
      }
      list.push(el);
    }
    // A thing inside a thing counts once: keep the inner one, the one you see.
    // Document order puts a wrapper right before the things inside it.
    var out = [];
    for (var j = 0; j < list.length; j++) {
      if (j + 1 < list.length && list[j].contains(list[j + 1])) continue;
      out.push(list[j]);
    }
    return out;
  };

  // Where the highlight may walk: an open dialog, or the whole page.
  var home = function () {
    var inside = (current && current.isConnected) || document.activeElement || document;
    for (var node = inside; node; node = node.parentElement) {
      if (node.matches && node.matches(DIALOG)) return node;
    }
    var open = [], all = document.querySelectorAll(DIALOG);
    for (var i = 0; i < all.length; i++) {
      if (alive(all[i])) open.push(all[i]);
    }
    // Pages often forget to move the focus into a dialog they opened.
    return open.length ? open[open.length - 1] : document;
  };

  // Still a real aim: alive, inside the walking area, and not covered up.
  var aimed = function (el) {
    if (!alive(el) || !home().contains(el)) return false;
    var r = el.getBoundingClientRect();
    var x = r.left + r.width / 2, y = r.top + r.height / 2;
    if (x >= 0 && x < innerWidth && y >= 0 && y < innerHeight) {
      var top = document.elementFromPoint(x, y);
      if (!top || (top !== el && !el.contains(top))) return false;
    }
    return true;
  };

  // The nearest thing in that direction, by the same rules as Vela's own menus.
  var pick = function (dir) {
    var root = home(), list = things(root);
    where = root;
    var from = current && root.contains(current) && alive(current) ? current : null;
    if (!from) {
      var at = document.activeElement;
      if (at && list.indexOf(at) >= 0) from = at;
    }
    // Nothing aimed at yet: start from the middle of the screen, where the
    // rules of a line do not apply yet and nearness alone decides.
    var a = from
      ? from.getBoundingClientRect()
      : { left: innerWidth / 2, top: innerHeight / 2, right: innerWidth / 2, bottom: innerHeight / 2, width: 0, height: 0 };
    var sideways = dir === 'left' || dir === 'right';
    var sign = dir === 'right' || dir === 'down' ? 1 : -1;
    var ax = a.left + a.width / 2, ay = a.top + a.height / 2;
    var best = null, bestScore = Infinity;
    for (var i = 0; i < list.length; i++) {
      var el = list[i];
      if (el === from) continue;
      var r = el.getBoundingClientRect();
      var x = r.left + r.width / 2, y = r.top + r.height / 2;
      var ahead = sideways ? (x - ax) * sign : (y - ay) * sign;
      // Really ahead, not just slightly misaligned on the same line.
      var clear = sideways ? (sign > 0 ? r.left - a.right : a.left - r.right) : sign > 0 ? r.top - a.bottom : a.top - r.bottom;
      if (ahead <= 1 || clear < -Math.min(a.height, r.height) * 0.45) continue;
      var overlap = sideways ? Math.min(a.bottom, r.bottom) - Math.max(a.top, r.top) : Math.min(a.right, r.right) - Math.max(a.left, r.left);
      var aside = overlap > 0 ? 0 : -overlap;
      var score = Math.max(clear, 0) + aside * 2.5 + (sideways ? Math.abs(y - ay) : Math.abs(x - ax)) * 0.2;
      // Off the line counts only once there is a line to be off.
      if (sideways && from && overlap <= 0) continue;
      if (score < bestScore) { best = el; bestScore = score; }
    }
    return best;
  };

  // Brings the aim into view, also inside rows that scroll sideways.
  var look = function (el) {
    el.scrollIntoView({ block: 'nearest', inline: 'nearest', behavior: calm() ? 'auto' : 'smooth' });
  };

  // Moves the highlight; false when there is nothing that way.
  var walk = function (dir) {
    var next = pick(dir);
    if (!next) return false;
    current = next;
    bold = false;
    draw();
    look(next);
    return true;
  };

  // ---- a lean-back layer ------------------------------------------------------
  // Some sites have no TV page a PC may reach: their desktop page becomes one.
  // None of this runs until the site's own script calls `velaTV.step`.

  // A tile of a TV row: a clickable thing big enough to aim at from the couch.
  // Bars of buttons and lines of lists never grow as tall as this.
  var tile = function (el) {
    var r = el.getBoundingClientRect();
    return r.width >= innerWidth / 12 && r.height >= Math.max(70, innerWidth / 24) && r.width <= r.height * 4;
  };

  // What the site told about itself, wrapped so a site may never break a page.
  var page = null;

  // Clutter no lean-back page needs, by names that are not the page's own.
  var JUNK = 'footer, [role="contentinfo"], [aria-label*="download the app" i], [aria-label*="get the app" i], [aria-label*="scarica l\'app" i], [aria-label*="scarica l’app" i]';

  // One stylesheet of ours: rules reach the page's new nodes too, so hidden
  // things stay hidden without watching anything.
  var sheet = function (text) {
    var el = document.createElement('style');
    el.textContent = text;
    (document.head || document.documentElement).appendChild(el);
  };

  // Couch size, a dark screen while the page loads, and no bars taking room.
  var cinema = function () {
    // Half as much again on a 1080p screen, the same share on any other:
    // Windows' own scaling is already inside the CSS pixel. The zoom sits on
    // the body, so the highlight above, drawn on the root, stays where it is.
    var size = function () {
      if (document.body) document.body.style.zoom = '' + Math.max(1, Math.min(3, innerWidth / 1280));
    };
    document.documentElement.style.background = '#000';
    document.documentElement.style.colorScheme = 'dark';
    sheet('html{scrollbar-width:none !important}::-webkit-scrollbar{width:0 !important;height:0 !important}');
    if (document.body) size();
    else addEventListener('DOMContentLoaded', safe(size));
    addEventListener('resize', safe(size));
  };

  // The site's own script calls this once, and the page becomes a lean-back one.
  var step = function (site) {
    if (page) return;
    page = {
      cards: safe(site.cards || tile),
      player: safe(site.player || function () {}),
      play: safe(site.play || function () {}),
      back: safe(site.back || function () {}),
    };
    cinema();
    sheet((site.hide ? JUNK + ',' + site.hide : JUNK) + '{display:none !important}');
  };

  // The tiles in the rows the eye sees: two tiles share a row when more than
  // half of the shorter one stands inside it.
  var rowsOf = function (list) {
    var sorted = list.slice().sort(function (a, b) {
      var ra = a.getBoundingClientRect(), rb = b.getBoundingClientRect();
      return ra.top - rb.top || ra.left - rb.left;
    });
    var rows = [];
    for (var i = 0; i < sorted.length; i++) {
      var r = sorted[i].getBoundingClientRect(), last = rows[rows.length - 1];
      if (last && Math.min(last.bottom, r.bottom) - Math.max(last.top, r.top) > Math.min(last.height, r.height) / 2) {
        last.tiles.push(sorted[i]);
        last.bottom = Math.max(last.bottom, r.bottom);
        last.height = Math.max(last.height, r.height);
      } else {
        rows.push({ tiles: [sorted[i]], top: r.top, bottom: r.bottom, height: r.height });
      }
    }
    return rows;
  };

  // One step of the TV layer: right and left walk the row, up and down go to
  // the neighbouring row at the same place across the screen. False when the
  // aim is not a tile, or no tile is there, so the plain walking takes over.
  var tvWalk = safe(function (dir) {
    if (!page || home() !== document) return false;
    var all = things(document), list = [];
    for (var i = 0; i < all.length; i++) {
      if (page.cards(all[i])) list.push(all[i]);
    }
    if (!list.length) return false;
    var rows = rowsOf(list), at = null, ri = 0, ti = 0;
    if (current && alive(current)) {
      // Aimed at something that is not a tile: that thing keeps the plain walk.
      if (list.indexOf(current) < 0) return false;
      for (var j = 0; j < rows.length; j++) {
        ti = rows[j].tiles.indexOf(current);
        if (ti >= 0) { at = current; ri = j; break; }
      }
    }
    if (!at) {
      // Nothing aimed yet: the tile nearest the middle of the screen starts.
      var best = null, score = Infinity;
      for (var k = 0; k < list.length; k++) {
        var r = list[k].getBoundingClientRect();
        var far = Math.abs(r.left + r.width / 2 - innerWidth / 2) + Math.abs(r.top + r.height / 2 - innerHeight / 2);
        if (far < score) { score = far; best = list[k]; }
      }
      if (best) { current = best; bold = true; draw(); look(best); }
      return true;
    }
    var row = rows[ri], next = null;
    if (dir === 'right' || dir === 'left') {
      // A row ends like a list does: nothing that way, no move.
      ti += dir === 'right' ? 1 : -1;
      if (ti < 0 || ti >= row.tiles.length) return true;
      next = row.tiles[ti];
    } else {
      // Past the first and the last row the plain walking takes over, which
      // is how the bar above the rows, and the one under them, are reached.
      var other = rows[ri + (dir === 'down' ? 1 : -1)];
      if (!other) return false;
      var fr = at.getBoundingClientRect(), x = fr.left + fr.width / 2, near = Infinity;
      for (var m = 0; m < other.tiles.length; m++) {
        var tr = other.tiles[m].getBoundingClientRect();
        var aside = Math.abs(tr.left + tr.width / 2 - x);
        if (aside < near) { near = aside; next = other.tiles[m]; }
      }
    }
    if (!next || next === at) return true;
    current = next;
    bold = true;
    draw();
    look(next);
    return true;
  });

  // Up and down leave a one-line field, unless the page uses them itself, for
  // the suggestions under it: so the page hears the key first and we ask after.
  addEventListener('keydown', safe(function (e) {
    var at = document.activeElement;
    var dir = e.key === 'ArrowUp' ? 'up' : e.key === 'ArrowDown' ? 'down' : '';
    if (!dir || e.defaultPrevented || e.ctrlKey || e.altKey || e.metaKey || e.shiftKey || e.isComposing) return;
    if (!at || at.tagName !== 'INPUT' || !writing(at) || /^(range|number|date|month|week|time|datetime-local)$/.test(at.type)) return;
    if (at.list || at.getAttribute('aria-expanded') === 'true' || alone()) return;
    // The field is where the player is, wherever the highlight was before.
    current = at;
    if (walk(dir)) { e.preventDefault(); at.blur(); }
  }));

  addEventListener('keydown', safe(function (e) {
    if (alone()) return stop();
    if (e.ctrlKey || e.altKey || e.metaKey || e.shiftKey || e.isComposing) return;
    if (writing(document.activeElement)) return;
    if (page && page.player()) {
      // A video has the keys now: the page itself seeks on the arrows, and
      // only the two face buttons stay ours.
      if (e.repeat) return;
      if (e.key === 'Enter') {
        if (page.play()) e.preventDefault();
      } else if (e.key === 'Escape') {
        // B leaves the player, which is an address of its own.
        e.preventDefault();
        history.back();
      }
      return;
    }
    if (page && e.key === 'Escape') {
      // B goes back: what the site closed itself, then the page before this
      // one. A dialog on screen keeps its own buttons, so B leaves it alone.
      if (e.repeat || home() !== document) return;
      e.preventDefault();
      if (!page.back()) history.back();
      return;
    }
    if (e.key === 'Enter') {
      if (current && !e.repeat) {
        // The page may have changed under the highlight: look again.
        if (aimed(current)) {
          e.preventDefault();
          current.click();
        } else {
          stop();
        }
      }
      return;
    }
    var dir = e.key === 'ArrowUp' ? 'up' : e.key === 'ArrowDown' ? 'down' : e.key === 'ArrowLeft' ? 'left' : e.key === 'ArrowRight' ? 'right' : '';
    if (!dir) return;
    // The page must not scroll under a highlight that just moved elsewhere.
    if (tvWalk(dir)) { e.preventDefault(); return; }
    if (walk(dir)) e.preventDefault();
  }), true);

  // The mouse points by itself: our highlight gets out of the way.
  var seen = null;
  addEventListener('mousemove', safe(function (e) {
    // Vela parks the cursor in this corner.
    if (e.clientX >= innerWidth - 3 && e.clientY >= innerHeight - 3) return;
    var moved = seen && (seen[0] !== e.screenX || seen[1] !== e.screenY);
    seen = [e.screenX, e.screenY];
    if (moved) stop();
  }), true);

  // Pages scroll and resize all the time: the highlight stays on its thing.
  addEventListener('scroll', safe(function () { if (current) draw(); }), true);
  addEventListener('resize', safe(function () { if (current) draw(); }));

  // Pages rewrite and move things all the time: follow what is still there,
  // and let go of what is gone, hidden or left outside the walking area.
  new MutationObserver(safe(function () {
    if (!current) return;
    if (!alive(current) || !home().contains(current)) return stop();
    draw();
  })).observe(document, { subtree: true, childList: true, attributes: true });

  document.addEventListener('fullscreenchange', safe(stop));

  // The lean-back layer: a site's own script turns it on, nothing else does.
  window.velaTV = { step: step };
})();
