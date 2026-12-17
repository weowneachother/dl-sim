/* viewer/index.html: controls, guided tour, readouts, timeline, follow panel and the table of runs. */
(function () {
  'use strict';
  var $ = function (id) { return document.getElementById(id); };
  var SEC_PER_WEEK = 0.8;

  var ROLES = [
    { role: 'mele', name: 'Mele', what: 'a fisher', intro: 'Mele works for a local fishing firm. Of everyone with that job, she lives in the poorest household.' },
    { role: 'mele_boss', name: 'Mele’s firm', what: 'local fishing', intro: 'The local fishing firm Mele works for.' },
    { role: 'store', name: 'the biggest shop', what: 'shops', intro: 'The largest shop on the island. Shops import most of what they sell, so a good part of each sale leaves the country.' },
    { role: 'store_owner', name: 'Sione', what: 'owns the biggest shop', intro: 'Sione owns the biggest shop. Without DL the whole profit of the shop goes to its owner, every week.' },
    { role: 'taufa', name: 'Taufa', what: 'a State clerk', intro: 'Taufa works for the State and lives in a household in the middle of the income range, the sixth tenth.' },
    { role: 'losa', name: 'Losa', what: 'no wage, no remittances', intro: 'Losa has no wage, and her household gets no money from relatives abroad. She is in the poorest tenth.' },
    { role: 'builder', name: 'the biggest builder', what: 'building', intro: 'The largest construction firm. Much of its work is paid for by the State.' },
    { role: 'cafe', name: 'the biggest service firm', what: 'services', intro: 'The largest firm in services: repairs, lodging, food, offices.' },
    { role: 'soe', name: 'the biggest public firm', what: 'public firms', intro: 'The largest State-owned company. Without DL its profit goes to the State; with DL the State keeps its stake, and buyers get theirs.' },
    { role: 'gov', name: 'the State', what: 'government', intro: 'The State earns most of its money from abroad: fishing licences, the .tv domain, its trust fund and donors. It pays a third of all wages.' },
    { role: 'fleet', name: 'the foreign fleets', what: 'outside Tuvalu', intro: 'Foreign fishing fleets pay the State for licences. With DL each payment is a trade like any other, so the fleets end up owning a sliver of the State, and the State of them.' }
  ];
  var ROLE_BY = {};
  ROLES.forEach(function (r) { ROLE_BY[r.role] = r; });
  var ORD = ['1st', '2nd', '3rd', '4th', '5th', '6th', '7th', '8th', '9th', '10th'];
  var ADOPT_LABEL = { full: 'everyone on DL from day one', endo: 'adoption grows from 10%', stall: 'adoption stalls at 5%' };
  var RES_LABEL = { r0: 'no reserve', q27: 'approved defaults' };

  var S = { adopt: 'endo', res: 'q27', world: 'dl', pos: 0, playing: false, speed: 1, follow: null, story: null, zoom: -1 };
  var T = null, map = null, loadingKey = null;
  var all = {};
  var reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;

  /* ---------- formatting ---------- */
  function money(v) {
    var a = Math.abs(v), s = v < 0 ? '−' : '';
    if (a >= 1e6) return s + 'A$' + (a / 1e6).toFixed(a >= 1e7 ? 1 : 2) + 'M';
    if (a >= 1e4) return s + 'A$' + Math.round(a / 1e3) + 'k';
    if (a >= 1e3) return s + 'A$' + (a / 1e3).toFixed(1) + 'k';
    return s + 'A$' + Math.round(a);
  }
  function pct(v, d) { return (v * 100).toFixed(d == null ? 0 : d) + '%'; }
  function g3(v) { return v.toFixed(3).replace(/^0/, '0'); }
  function signed(v, f) { return (v > 0 ? '+' : v < 0 ? '−' : '±') + f(Math.abs(v)); }
  function esc(s) { return String(s).replace(/[&<>"]/g, function (c) { return { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]; }); }
  function key() { return S.adopt + '_' + S.res; }
  function fi() { return Math.max(0, Math.min(T.frames.length - 1, Math.floor(S.pos))); }
  function week(i) { return Math.round(T.frames[i].d / 7); }

  /* ---------- names for refs ---------- */
  function nameOf(ref) {
    if (!T) return ref;
    var fx = T.x.follow;
    for (var r in fx) if (fx[r].ref === ref) return ROLE_BY[r].name;
    var c = ref[0], i = +ref.slice(1), m = T.meta;
    if (c === 'a') return 'an adult, ' + ORD[m.hh.dec[m.adults.hh[i]]] + ' tenth';
    if (c === 'b') return 'a ' + singular(map.sectorName(m.biz.kind[i])) + ' firm';
    if (c === 'g') return 'the State';
    if (c === 'x') return map.extName(i);
    return 'the genesis account';
  }
  function singular(s) { return s === 'shops' ? 'shop' : s === 'public firms' ? 'public' : s; }

  /* ---------- controls ---------- */
  function pressed(sel, attr, val) {
    document.querySelectorAll(sel).forEach(function (b) { b.setAttribute('aria-pressed', String(b.getAttribute(attr) === String(val))); });
  }
  function syncControls() {
    pressed('[data-world]', 'data-world', S.world);
    pressed('[data-adopt]', 'data-adopt', S.adopt);
    pressed('[data-res]', 'data-res', S.res);
    pressed('[data-speed]', 'data-speed', S.speed);
    var p = $('play');
    p.innerHTML = S.playing ? '&#10073;&#10073; pause' : (T && S.pos >= T.frames.length - 1.001 ? '&#8635; again' : '&#9656; play');
    p.setAttribute('aria-label', S.playing ? 'Pause' : 'Play');
  }
  function bind() {
    document.querySelectorAll('[data-world]').forEach(function (b) {
      b.addEventListener('click', function () { setWorld(b.getAttribute('data-world')); });
    });
    document.querySelectorAll('[data-adopt]').forEach(function (b) {
      b.addEventListener('click', function () { S.adopt = b.getAttribute('data-adopt'); switchRun(); });
    });
    document.querySelectorAll('[data-res]').forEach(function (b) {
      b.addEventListener('click', function () { S.res = b.getAttribute('data-res'); switchRun(); });
    });
    document.querySelectorAll('[data-speed]').forEach(function (b) {
      b.addEventListener('click', function () { S.speed = +b.getAttribute('data-speed'); syncControls(); });
    });
    $('play').addEventListener('click', togglePlay);
    $('scrub').addEventListener('input', function () { seek(+this.value); });
    $('zoomout').addEventListener('click', function () { zoom(-1); });
    document.addEventListener('keydown', function (e) {
      var tag = (e.target.tagName || '').toLowerCase();
      if (e.key === 'Escape' && S.zoom >= 0) { zoom(-1); e.preventDefault(); return; }
      if (tag === 'input' || tag === 'button' || tag === 'textarea') return;
      if (e.key === ' ' && inView()) { togglePlay(); e.preventDefault(); }
    });
    var cv = $('cv');
    cv.addEventListener('mousemove', function (e) { hover(e, false); });
    cv.addEventListener('mouseleave', function () { $('tip').style.display = 'none'; cv.style.cursor = 'default'; });
    cv.addEventListener('click', function (e) { hover(e, true); });
    window.addEventListener('resize', debounce(function () { if (map) { map.resize(); drawTimelineBase(); } }, 120));
  }
  function inView() { var r = $('stage').getBoundingClientRect(); return r.bottom > 0 && r.top < innerHeight; }
  function debounce(f, ms) { var t; return function () { clearTimeout(t); t = setTimeout(f, ms); }; }

  function togglePlay() {
    if (!T) return;
    if (!S.playing && S.pos >= T.frames.length - 1.001) seek(0);
    S.playing = !S.playing;
    syncControls();
  }
  function setWorld(w) {
    S.world = w;
    map.set({ world: w });
    syncControls(); updateReadouts(); updateStory(); drawTimelineBase();
  }
  function seek(p) {
    S.pos = Math.max(0, Math.min(T.frames.length - 1, p));
    map.set({ pos: S.pos });
    updateReadouts(); updateStory(); syncControls();
  }
  function zoom(k) {
    S.zoom = k;
    map.zoom(k);
    $('zoomout').style.display = k >= 0 ? 'block' : 'none';
    pressed('[data-zoom]', 'data-zoom', k);
    updateSectorPanel();
  }

  /* ---------- runs ---------- */
  function switchRun() {
    syncControls();
    var k = key();
    loadingKey = k;
    $('loading').style.display = 'flex';
    DLS.load(k).then(function (t) {
      if (loadingKey !== k) return;
      all[k] = t;
      T = t;
      $('loading').style.display = 'none';
      var n = T.frames.length;
      $('scrub').max = String(n - 1);
      S.pos = Math.min(S.pos, n - 1);
      map.setTrace(T);
      map.set({ pos: S.pos, world: S.world });
      drawTimelineBase(); updateReadouts(); updateStory(); updateSectorPanel(); fillWho(); syncControls();
      highlightTableRow();
    }).catch(function (err) {
      $('loading').textContent = 'This run is not available (' + err.message + ').';
    });
  }

  /* ---------- readouts ---------- */
  function pair(el, b, d, f, better) {
    var cls = S.world === 'base' ? 'v only-b' : S.world === 'dl' ? 'v only-d' : 'v';
    var html = '<span class="b">' + f(b) + '</span><span class="ar">&rarr;</span><span class="d">' + f(d) + '</span>';
    el.className = cls;
    el.innerHTML = html;
  }
  function updateReadouts() {
    if (!T) return;
    var i = fi(), f = T.frames[i];
    $('r-week').textContent = 'week ' + week(i) + ' of ' + week(T.frames.length - 1);
    $('r-mode').innerHTML = S.world === 'base' ? 'without DL' : S.world === 'dl' ? 'with DL' : 'without &rarr; <span style="color:var(--red)">with DL</span>';
    pair($('r-gini'), f.gb, f.gd, function (v) { return v.toFixed(3); });
    pair($('r-pov'), f.pvb, f.pvd, function (v) { return pct(v, 1); });
    pair($('r-med'), f.mb, f.md, function (v) { return money(v); });
    pair($('r-os'), f.osb, f.osd, function (v) { return pct(v, 1); });
    pair($('r-og'), f.ogb, f.ogd, function (v) { return v.toFixed(3); });
    pair($('r-sg'), f.sgb, f.sgd, function (v) { return v.toFixed(3); });
    pair($('r-gov'), f.gov[0], f.gov[1], money);
    var g = $('r-gdp'); g.className = 'v'; g.innerHTML = money(f.gdp) + '<span class="chg">same in both worlds</span>';
    var ad = $('r-ad'); ad.className = 'v';
    ad.innerHTML = S.world === 'base' ? '<span class="b">&mdash;</span>' : pct(f.ad[0]) + ' / ' + pct(f.ad[1]) + ' / ' + (f.ad[2] > 0.5 ? 'yes' : 'no');
    var lk = $('r-leak'); lk.className = 'v';
    lk.innerHTML = S.world === 'base' ? '<span class="b">&mdash;</span>' : pct(f.leak, 1);
    decileDots(f);
    note(f, i);
  }
  function note(f, i) {
    var el = $('r-note'), last = i === T.frames.length - 1;
    var txt;
    if (S.adopt === 'stall') txt = 'With adoption stuck near 5%, almost no profit goes through the graph, so the two worlds barely differ. DL only reaches people who use it.<sup>SIM_ECONOMIA §9</sup>';
    else if (S.world === 'base') txt = 'Without DL, ownership income is concentrated in the few households that own a firm. That is the near-1 Gini of ownership income above.';
    else if (S.res === 'q27') txt = 'With the approved defaults, a firm keeps half of itself and declares profit minus a normal return on capital. That return goes straight to the owner. The rest goes through the graph.<sup>DESIGN §3.4, Q27</sup>';
    else txt = 'With no reserve, every sale gives away a little more of the firm, and all declared profit goes through the graph.<sup>SIM_ECONOMIA §5</sup>';
    if (last && S.world !== 'base') txt += ' Output is identical in both worlds because this simulator has no feedback from income to effort or investment. See the costs section.';
    el.innerHTML = txt;
  }
  function decileDots(f) {
    var el = $('r-dots');
    var W = el.clientWidth || 300, rowH = 15, top = 16, H = top + rowH * 10 + 18;
    var lo = Math.log(800), hi = Math.log(60000);
    var X = function (v) { return 34 + (Math.log(Math.max(800, v)) - lo) / (hi - lo) * (W - 44); };
    var s = '<svg viewBox="0 0 ' + W + ' ' + H + '" height="' + H + '"><text x="0" y="9">income per person by tenth, log scale</text>';
    [1000, 3000, 10000, 30000].forEach(function (v) {
      s += '<line x1="' + X(v) + '" x2="' + X(v) + '" y1="' + (top - 2) + '" y2="' + (top + rowH * 10) + '" stroke="var(--rule2)"/>';
      s += '<text x="' + X(v) + '" y="' + (top + rowH * 10 + 12) + '" text-anchor="middle">' + (v >= 1000 ? v / 1000 + 'k' : v) + '</text>';
    });
    for (var d = 0; d < 10; d++) {
      var b = f.dec[d * 6], dl = f.dec[d * 6 + 1], y = top + rowH * (9 - d) + rowH / 2;
      s += '<text x="0" y="' + (y + 3) + '">' + ORD[d] + '</text>';
      if (S.world !== 'dl') s += '<circle cx="' + X(b) + '" cy="' + y + '" r="3.2" fill="none" stroke="var(--ink)" stroke-width="1.1"/>';
      if (S.world !== 'base') {
        if (S.world === 'diff') s += '<line x1="' + X(b) + '" x2="' + X(dl) + '" y1="' + y + '" y2="' + y + '" stroke="var(--red)" stroke-width="1.4"/>';
        s += '<circle cx="' + X(dl) + '" cy="' + y + '" r="3.2" fill="var(--red)"/>';
      }
    }
    el.innerHTML = s + '</svg>';
  }

  /* ---------- timeline ---------- */
  var tlBase = null;
  function drawTimelineBase() {
    if (!T) return;
    var cv = $('tl'), dpr = Math.min(2, devicePixelRatio || 1), W = cv.clientWidth, H = 64;
    cv.width = W * dpr; cv.height = H * dpr;
    tlBase = document.createElement('canvas'); tlBase.width = cv.width; tlBase.height = cv.height;
    var c = tlBase.getContext('2d'); c.setTransform(dpr, 0, 0, dpr, 0, 0);
    var F = T.frames, n = F.length, cs = getComputedStyle(document.documentElement);
    var ink = cs.getPropertyValue('--ink').trim(), red = cs.getPropertyValue('--red').trim(), soft = cs.getPropertyValue('--soft').trim(), hl = cs.getPropertyValue('--hl').trim(), rule = cs.getPropertyValue('--rule').trim();
    var gmin = 1, gmax = 0;
    F.forEach(function (f) { gmin = Math.min(gmin, f.gb, f.gd); gmax = Math.max(gmax, f.gb, f.gd); });
    gmin -= 0.02; gmax += 0.02;
    var X = function (i) { return 2 + i / (n - 1) * (W - 4 - (W < 500 ? 0 : 150)); };
    var Y = function (g) { return 6 + (1 - (g - gmin) / (gmax - gmin)) * (H - 20); };
    // Adoption, as a pale area under everything.
    c.fillStyle = hl; c.beginPath(); c.moveTo(X(0), H - 12);
    F.forEach(function (f, i) { c.lineTo(X(i), H - 12 - f.ad[0] * (H - 26)); });
    c.lineTo(X(n - 1), H - 12); c.closePath(); c.fill();
    // Year ticks.
    c.strokeStyle = rule; c.lineWidth = 1; c.fillStyle = soft; c.font = '10px "IBM Plex Mono", monospace';
    F.forEach(function (f, i) {
      // The last frame (day 730) only closes year 2: no "year 3" tick.
      if (i && i < n - 1 && Math.floor(F[i - 1].d / 365) !== Math.floor(f.d / 365)) {
        c.beginPath(); c.moveTo(X(i), 2); c.lineTo(X(i), H - 12); c.stroke();
        c.fillText('year ' + (Math.floor(f.d / 365) + 1), X(i) + 4, H - 2);
      }
    });
    c.fillText('year 1', X(0) + 2, H - 2);
    function series(get, color, w) {
      c.strokeStyle = color; c.lineWidth = w; c.beginPath();
      F.forEach(function (f, i) { var y = Y(get(f)); if (i) c.lineTo(X(i), y); else c.moveTo(X(i), y); });
      c.stroke();
    }
    series(function (f) { return f.gb; }, S.world === 'dl' ? rule : ink, 1.3);
    if (S.world !== 'base') series(function (f) { return f.gd; }, red, 1.8);
    if (W >= 500) {
      c.font = '11px "IBM Plex Mono", monospace';
      var lb = F[n - 1];
      c.fillStyle = S.world === 'dl' ? soft : ink; c.fillText('Gini without DL ' + lb.gb.toFixed(2), X(n - 1) + 8, Y(lb.gb) + 4);
      if (S.world !== 'base') {
        var yb = Y(lb.gb), yd = Y(lb.gd);
        if (Math.abs(yd - yb) < 12) yd = yb + (yd >= yb ? 12 : -12);
        c.fillStyle = red; c.fillText('with DL ' + lb.gd.toFixed(2), X(n - 1) + 8, yd + 4);
      }
      c.fillStyle = soft; c.fillText('shaded: adults on DL', X(n - 1) + 8, H - 2);
    }
    tlBase.X = X;
    $('t-end').textContent = 'week ' + week(n - 1);
  }
  function drawTimeline() {
    if (!tlBase) return;
    var cv = $('tl'), c = cv.getContext('2d'), dpr = Math.min(2, devicePixelRatio || 1);
    c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, cv.width, cv.height); c.drawImage(tlBase, 0, 0);
    c.setTransform(dpr, 0, 0, dpr, 0, 0);
    var x = tlBase.X(S.pos);
    c.strokeStyle = getComputedStyle(document.documentElement).getPropertyValue('--ink').trim();
    c.lineWidth = 1.5; c.beginPath(); c.moveTo(x, 0); c.lineTo(x, 52); c.stroke();
    $('t-now').textContent = 'week ' + week(fi());
    $('scrub').value = String(Math.round(S.pos));
    $('scrub').setAttribute('aria-valuetext', 'week ' + week(fi()));
  }

  /* ---------- hover and click on the map ---------- */
  function hover(e, click) {
    if (!T) return;
    var r = $('cv').getBoundingClientRect(), mx = e.clientX - r.left, my = e.clientY - r.top;
    var h = map.hit(mx, my), tip = $('tip');
    $('cv').style.cursor = h ? 'pointer' : 'default';
    if (!h) { tip.style.display = 'none'; return; }
    var html = tipFor(h);
    if (html) {
      tip.innerHTML = html; tip.style.display = 'block';
      var tw = tip.offsetWidth, th = tip.offsetHeight, sw = $('stage').clientWidth;
      tip.style.left = Math.max(0, Math.min(sw - tw, mx + 14)) + 'px';
      tip.style.top = Math.max(0, my - th - 12) + 'px';
    } else tip.style.display = 'none';
    if (!click) return;
    if (h.type === 's') zoom(h.k);
    else if (h.type === 'h') { S.story = { type: 'h', h: h.h }; S.follow = null; map.set({ focus: null, pinned: 'hh' + h.h }); pinHousehold(h.h); updateStory(); pressedWho(); }
    else if (h.type === 'b' || h.type === 'g' || h.type === 'x') {
      var role = roleOf(h.ref);
      if (role) follow(role);
      else if (h.type === 'b' && S.zoom < 0) zoom(T.meta.biz.kind[h.b]);
    }
  }
  function pinHousehold(h) {
    // Point the map highlight at the household's first adult.
    var m = T.meta;
    for (var a = 0; a < m.adults.hh.length; a++) if (m.adults.hh[a] === h) { map.set({ pinned: 'a' + a }); return; }
  }
  function roleOf(ref) { var fx = T.x.follow; for (var r in fx) if (fx[r].ref === ref) return r; return null; }
  function tipFor(h) {
    var m = T.meta, f = T.frames[fi()];
    if (h.type === 'h') {
      var snap = T.hh[T.x.hhAt[fi()]], b = snap.b[h.h], d = snap.dl[h.h];
      var s = '<b>Household, ' + ORD[h.d] + ' tenth</b>, ' + m.hh.size[h.h] + ' people<br>';
      s += 'income per person: ' + money(b) + ' without DL, ' + money(d) + ' with (' + signed((d - b) / Math.max(1, b), function (v) { return pct(v, 1); }) + ')';
      if (snap.o[h.h] > 0) s += '<br>from owning things: ' + money(snap.o[h.h]) + ' per person';
      s += '<br>' + (snap.on[h.h] === '1' ? 'uses DL' : 'not on DL yet') + (T.x.hhOwner[h.h] ? ' &middot; owns a firm' : '');
      return s + '<br><span style="color:var(--soft)">click to follow this household</span>';
    }
    if (h.type === 'd') return '<b>' + ORD[h.d] + ' tenth of households</b><br>mean income per person ' + money(f.dec[h.d * 6]) + ' &rarr; ' + money(f.dec[h.d * 6 + 1]);
    if (h.type === 's') {
      var k = h.k;
      return '<b>' + map.sectorName(k) + '</b>, ' + T.x.bizBySec[k].length + ' firms<br>sales ' + money(f.sec[k * 9] * f.an) + ' a year, profit ' + money(f.sec[k * 9 + 2] * f.an) + '<br>' + pct(f.sec[k * 9 + 6]) + ' of its firms on DL<br><span style="color:var(--soft)">click to look inside</span>';
    }
    if (h.type === 'b') {
      var bi = h.b, o = m.biz.owner[bi], role = roleOf(h.ref);
      var s2 = '<b>' + (role ? ROLE_BY[role].name : 'A ' + singular(map.sectorName(m.biz.kind[bi])) + ' firm') + '</b><br>' + m.biz.emp[bi] + ' staff';
      s2 += ' &middot; owner: ' + (o < 0 ? 'the State' : 'a household in the ' + ORD[m.hh.dec[m.adults.hh[o]]] + ' tenth');
      if (m.biz.evade[bi] > 0) s2 += '<br>hides part of its profit';
      return s2 + (role ? '<br><span style="color:var(--soft)">click to follow</span>' : '');
    }
    if (h.type === 'g') return '<b>The State</b><br>revenue ' + money(f.gov[0]) + ' without DL, ' + money(f.gov[1]) + ' with<br><span style="color:var(--soft)">click to follow</span>';
    if (h.type === 'x') return '<b>' + esc(map.extName(h.e)) + '</b>' + (h.e === 0 ? '<br><span style="color:var(--soft)">click to follow</span>' : '');
    return null;
  }

  /* ---------- sector panel ---------- */
  function updateSectorPanel() {
    var el = $('secpanel');
    if (!T || S.zoom < 0) { el.hidden = true; return; }
    var k = S.zoom, f = T.frames[fi()], an = f.an, C = T.x.C, K = T.x.K, sec = f.sec.slice(k * 9, k * 9 + 9);
    var groups = [['tenths 1–5', function (c) { return c < 5; }], ['6–9', function (c) { return c >= 5 && c < 9; }], ['top tenth', function (c) { return c === 9; }],
      ['other firms', function (c) { return c >= 10 && c < 10 + K; }], ['the State', function (c) { return c === T.x.cls.G; }], ['abroad', function (c) { return c === T.x.cls.X; }]];
    function split(get) {
      var v = groups.map(function (g) { var s = 0; for (var c = 0; c < C; c++) if (g[1](c)) s += get(c); return s; });
      var tot = v.reduce(function (a, b) { return a + b; }, 0) || 1;
      return v.map(function (x) { return x / tot; });
    }
    var base = split(function (c) { return f.bpf[k * C + c]; });
    var dl = split(function (c) { return f.dir[k * C + c] + f.cas[k * C + c]; });
    function bar(v, label) {
      var s = '<div class="sbar"><span>' + label + '</span><div>';
      v.forEach(function (x, i) { if (x > 0.004) s += '<i class="g' + i + '" style="width:' + (x * 100).toFixed(1) + '%" title="' + groups[i][0] + ' ' + pct(x) + '"></i>'; });
      return s + '</div></div>';
    }
    var html = '<h4>' + map.sectorName(k) + '</h4><table>';
    html += '<tr><td>firms</td><td>' + T.x.bizBySec[k].length + '</td></tr>';
    html += '<tr><td>sales a year</td><td>' + money(sec[0] * an) + '</td></tr>';
    html += '<tr><td>of which imported</td><td>' + money(sec[1] * an) + '</td></tr>';
    html += '<tr><td>profit a year</td><td>' + money(sec[2] * an) + '</td></tr>';
    if (S.world !== 'base') {
      html += '<tr><td>firms on DL</td><td>' + pct(sec[6]) + '</td></tr>';
      html += '<tr><td>declared through DL</td><td>' + money(sec[5] * an) + '</td></tr>';
      if (sec[4] > 0) html += '<tr><td>normal return, to owner</td><td>' + money(sec[4] * an) + '</td></tr>';
      if (sec[3] > 0) html += '<tr><td>hidden, to owner</td><td>' + money(sec[3] * an) + '</td></tr>';
      html += '<tr><td>firm owns of itself, median</td><td>' + pct(sec[7]) + '</td></tr>';
      html += '<tr><td>outside owners, mean</td><td>' + Math.round(sec[8]) + '</td></tr>';
    }
    html += '</table><p>Where its profit goes</p>' + bar(base, 'without DL') + (S.world !== 'base' ? bar(dl, 'with DL') : '');
    html += '<div class="skey">' + groups.map(function (g, i) { return '<span><i class="g' + i + '"></i>' + g[0] + '</span>'; }).join('') + '</div>';
    html += '<p class="fine">Lines are ownership stakes in a sample of accounts. Which dots are shown as on DL is illustrative; the share is from the run.</p>';
    el.innerHTML = html;
    el.hidden = false;
  }

  /* ---------- follow ---------- */
  function fillWho() {
    var ul = $('who');
    if (ul.childNodes.length) return;
    ROLES.forEach(function (r) {
      if (!T.x.follow[r.role]) return;
      var li = document.createElement('li'), b = document.createElement('button');
      b.type = 'button'; b.setAttribute('data-role', r.role); b.setAttribute('aria-pressed', 'false');
      b.innerHTML = '<span>' + esc(r.name) + '</span><small>' + esc(r.what) + '</small>';
      b.addEventListener('click', function () { follow(S.follow === r.role ? null : r.role); });
      li.appendChild(b); ul.appendChild(li);
    });
  }
  function pressedWho() { pressed('#who button', 'data-role', S.follow || '-'); }
  function follow(role) {
    S.follow = role;
    S.story = role ? { type: 'role', role: role } : null;
    map.set({ focus: role ? T.x.follow[role].ref : null, pinned: null });
    pressedWho(); updateStory();
  }

  function spark(vals, labels, colors, now, fmt) {
    var W = 560, H = 90, n = vals[0].length;
    var mn = Infinity, mx = -Infinity;
    vals.forEach(function (v) { v.forEach(function (x) { if (x < mn) mn = x; if (x > mx) mx = x; }); });
    if (mx - mn < 1e-9) { mx += 1; mn -= 1; }
    var pad = (mx - mn) * 0.08; mn -= pad; mx += pad;
    var X = function (i) { return 4 + i / Math.max(1, n - 1) * (W - 130); }, Y = function (v) { return 8 + (1 - (v - mn) / (mx - mn)) * (H - 22); };
    var s = '<svg viewBox="0 0 ' + W + ' ' + H + '" preserveAspectRatio="xMinYMid meet">';
    s += '<line x1="' + X(now) + '" x2="' + X(now) + '" y1="2" y2="' + (H - 12) + '" stroke="var(--rule)"/>';
    vals.forEach(function (v, j) {
      var d = v.map(function (x, i) { return (i ? 'L' : 'M') + X(i).toFixed(1) + ' ' + Y(x).toFixed(1); }).join('');
      s += '<path d="' + d + '" fill="none" stroke="' + colors[j] + '" stroke-width="' + (j ? 1.8 : 1.3) + '"/>';
      s += '<circle cx="' + X(now) + '" cy="' + Y(v[now]) + '" r="3" fill="' + colors[j] + '"/>';
      s += '<text x="' + (X(n - 1) + 8) + '" y="' + (Y(v[n - 1]) + 3 + (j && Math.abs(Y(v[n - 1]) - Y(vals[0][n - 1])) < 11 ? 11 : 0)) + '" style="fill:' + colors[j] + '">' + labels[j] + ' ' + fmt(v[n - 1]) + '</text>';
    });
    s += '<text x="4" y="' + (H - 1) + '">week 1</text><text x="' + (W - 130) + '" y="' + (H - 1) + '" text-anchor="end">week ' + week(T.frames.length - 1) + '</text>';
    return '<div class="spark">' + s + '</svg></div>';
  }
  function fg(label, v, red) { return '<div class="fg"><span>' + label + '</span><b' + (red ? ' class="r"' : '') + '>' + v + '</b></div>'; }
  function holdTable(list, head) {
    if (!list || !list.length) return '';
    var s = '<table><tr><td colspan="2" style="color:var(--soft)">' + head + '</td></tr>';
    list.forEach(function (h) { s += '<tr><td>' + esc(nameOf(h[0])) + '</td><td class="r">' + pct(h[1], h[1] < 0.01 ? 2 : 1) + '</td></tr>'; });
    return s + '</table>';
  }

  function updateStory() {
    var el = $('story');
    if (!T || !S.story) return;
    var i = fi(), F = T.frames, m = T.meta, dlw = S.world !== 'base';
    var red = 'var(--red)', ink = 'var(--ink)', soft = 'var(--soft)';
    if (S.story.type === 'h') {
      var h = S.story.h, H = T.hh, si = T.x.hhAt[i], snap = H[si];
      var s = '<h3>A household in the ' + ORD[m.hh.dec[h]] + ' tenth</h3><div class="sub">' + m.hh.size[h] + ' people &middot; ' + (T.x.hhOwner[h] ? 'owns a firm' : 'owns no firm') + ' &middot; ' + (snap.on[h] === '1' ? 'on DL' : 'not on DL') + ' &middot; week ' + week(i) + '</div>';
      var b = snap.b[h], d = snap.dl[h];
      s += '<div class="figs">' + fg('income per person, without DL', money(b)) + fg('with DL', money(d), true) + fg('change', signed((d - b) / Math.max(1, b), function (v) { return pct(v, 1); }), true) + fg('from owning things, with DL', money(snap.o[h])) + '</div>';
      s += '<p>' + householdSentence(b, d, snap.o[h], T.x.hhOwner[h]) + '</p>';
      s += spark([H.map(function (x) { return x.b[h]; }), H.map(function (x) { return x.dl[h]; })], ['without', 'with DL'], [ink, red], si, money);
      el.innerHTML = s; return;
    }
    var r = ROLE_BY[S.story.role], fx = T.x.follow[r.role], f = F[i].f[fx.ix], ref = fx.ref;
    var head = '<h3>' + esc(r.name.charAt(0).toUpperCase() + r.name.slice(1)) + (r.role === 'mele' || r.role === 'taufa' || r.role === 'losa' || r.role === 'store_owner' ? ', ' + esc(r.what) : '') + '</h3>';
    var c = ref[0], idx = +ref.slice(1), sub = [], s2 = '';
    var onSince = null;
    for (var j = 0; j <= i; j++) if (F[j].f[fx.ix].on) { onSince = j; break; }
    var onTxt = f.on ? 'on DL since week ' + week(onSince) : 'not on DL yet';
    if (c === 'a') {
      var hh = m.adults.hh[idx];
      sub.push('household of ' + m.hh.size[hh], ORD[m.hh.dec[hh]] + ' tenth', onTxt);
      s2 += '<div class="figs">' + fg('income a year, without DL', money(f.ib)) + fg('with DL', money(f.id), true) +
        fg('from owning things, without', money(f.ob)) + fg('with DL', money(f.od), true) +
        fg('stakes held in other accounts', f.nh) + fg('accounts with a stake in them', f.no) + '</div>';
      var casc = Math.max(0, f.od - f.direct - f.self);
      var p = '<p>' + r.intro + ' ';
      if (!dlw) p += 'Without DL, ' + (f.ob > 0 ? 'the profit of the firm they own adds ' + money(f.ob) + ' a year to a wage of ' + money(f.ib - f.ob) + '.' : 'their income is their wage, ' + money(f.ib) + ' a year, and no profit reaches them.');
      else {
        p += 'At week ' + week(i) + ', with DL, ' + money(f.od) + ' a year of their income comes from owning things';
        if (f.ob > 0) p += ', against ' + money(f.ob) + ' without DL. Of that, ' + money(f.direct + f.self) + ' still comes straight from their own firm (the part it keeps of itself, hidden profit and the normal return) and ' + money(casc) + ' through stakes in others.';
        else p += ': stakes picked up by buying and working, ' + f.nh + ' of them so far.';
        p += ' Income changes by ' + signed((f.id - f.ib) / Math.max(1, f.ib), function (v) { return pct(v, 1); }) + '.';
      }
      s2 += p + '</p>';
      s2 += spark([F.map(function (x) { return x.f[fx.ix].ib; }), F.map(function (x) { return x.f[fx.ix].id; })], ['without', 'with DL'], [ink, red], i, money);
      if (dlw) s2 += holdTable(f.hold, 'largest stakes held') ;
    } else if (c === 'b') {
      var o = m.biz.owner[idx];
      sub.push(map.sectorName(m.biz.kind[idx]), m.biz.emp[idx] + ' staff', 'owner: ' + (o < 0 ? 'the State' : nameOf('a' + o)), onTxt);
      s2 += '<div class="figs">' + fg('sales a year', money(f.sales)) + fg('profit a year', money(f.p)) +
        (dlw ? fg('declared through DL', money(f.decl), true) + fg('owns of itself', pct(f.selfw, 1), true) + fg('outside owners', f.hold_n) + fg('stakes it holds', f.nh) : '') + '</div>';
      var p2 = '<p>' + r.intro + ' ';
      if (!dlw) p2 += 'Without DL, all ' + money(f.p) + ' of yearly profit goes to ' + (o < 0 ? 'the State' : 'its owner') + '.';
      else if (!f.on) p2 += 'It is not on DL yet, so its profit still goes whole to ' + (o < 0 ? 'the State' : 'its owner') + '.';
      else {
        p2 += 'Each sale to a DL account leaves a slice of the firm with the buyer. By week ' + week(i) + ' it owns ' + pct(f.selfw, 1) + ' of itself and ' + f.hold_n + ' accounts own the rest. ';
        p2 += 'Of ' + money(f.p) + ' profit a year, ' + money(f.decl) + ' is declared and split by those shares';
        if (f.ev > 0) p2 += '; ' + money(f.ev) + ' is hidden and goes to the owner directly';
        p2 += '.';
        if (S.res === 'q27') p2 += ' The reserve stops the firm’s share of itself from falling below half, and the normal return on its capital is not declared.';
      }
      s2 += p2 + '</p>';
      if (dlw) {
        s2 += spark([F.map(function (x) { return x.f[fx.ix].selfw; })], ['owns of itself'], [red], i, function (v) { return pct(v); });
        s2 += holdTable(f.owners, 'largest outside owners');
      } else s2 += spark([F.map(function (x) { return x.f[fx.ix].p; })], ['profit'], [ink], i, money);
    } else if (c === 'g') {
      sub.push(onTxt);
      s2 += '<div class="figs">' + fg('revenue a year, without DL', money(f.rb)) + fg('with DL', money(f.rd), true) + (dlw ? fg('owns of itself', pct(f.selfw, 1), true) + fg('stakes it holds', f.nh) + fg('accounts holding it', f.no) : '') + '</div>';
      var p3 = '<p>' + r.intro + ' ';
      if (dlw) p3 += 'With DL, its revenue is ' + signed((f.rd - f.rb) / Math.max(1, f.rb), function (v) { return pct(v, 1); }) + ' against the world without DL: it gives up part of the profit of its public firms to their buyers and gains stakes in the firms it buys from and pays wages through.';
      s2 += p3 + '</p>';
      s2 += spark([F.map(function (x) { return x.f[fx.ix].rb; }), F.map(function (x) { return x.f[fx.ix].rd; })], ['without', 'with DL'], [ink, red], i, money);
      if (dlw) s2 += holdTable(f.hold, 'largest stakes held') + holdTable(f.owners, 'largest holders');
    } else {
      sub.push(onTxt);
      s2 += '<div class="figs">' + (dlw ? fg('owns of itself', pct(f.selfw, 1), true) + fg('stakes it holds', f.nh) + fg('accounts holding it', f.no) + fg('income from stakes, a year', money(f.kept)) : '') + '</div>';
      s2 += '<p>' + r.intro + (dlw ? '' : ' Switch to the world with DL to see its stakes.') + '</p>';
      if (dlw) s2 += holdTable(f.hold, 'largest stakes held') + holdTable(f.owners, 'largest holders');
    }
    el.innerHTML = head + '<div class="sub">' + sub.map(esc).join(' &middot; ') + '</div>' + s2;
  }
  function householdSentence(b, d, o, owner) {
    var g = (d - b) / Math.max(1, b);
    if (S.world === 'base') return 'Without DL this household lives on wages, remittances, transfers and what it grows or catches' + (owner ? ', plus the whole profit of the firm it owns.' : '.');
    if (Math.abs(g) < 0.005) return 'DL makes no visible difference to this household yet.';
    if (g > 0) return 'With DL it receives profit from firms it buys from or works for, worth ' + money(o) + ' per person a year, and its income rises ' + pct(g, 1) + '.';
    return 'This household owns a firm. With DL part of that firm’s profit goes to its customers and staff, so its income falls ' + pct(-g, 1) + '.';
  }

  /* ---------- the table of runs ---------- */
  function fillTable() {
    var rows = [['full', 'r0'], ['full', 'q27'], ['endo', 'r0'], ['endo', 'q27'], ['stall', 'r0'], ['stall', 'q27']];
    var html = '<thead><tr><th>Run</th><th>Gini<br>without &rarr; with</th><th>Median<br>change</th><th>Below poverty line<br>without &rarr; with</th><th>Households<br>better off</th><th>Firm owners<br>better off</th><th>Adults<br>on DL</th><th>State<br>revenue</th></tr></thead><tbody>';
    rows.forEach(function (r) {
      var k = r[0] + '_' + r[1], t = all[k];
      var label = ADOPT_LABEL[r[0]].replace(/^./, function (c) { return c.toUpperCase(); }) + (r[1] === 'q27' ? ', approved defaults' : ', no reserve');
      if (!t) { html += '<tr data-k="' + k + '"><td>' + label + '</td><td colspan="7">not loaded</td></tr>'; return; }
      var s = DLS.summary(t);
      html += '<tr data-k="' + k + '"><td>' + label + '</td><td>' + s.gb.toFixed(3) + ' &rarr; <span class="r">' + s.gd.toFixed(3) + '</span></td>' +
        '<td>' + signed((s.md - s.mb) / s.mb, function (v) { return pct(v, 1); }) + '</td>' +
        '<td>' + pct(s.pvb, 1) + ' &rarr; ' + pct(s.pvd, 1) + '</td><td>' + pct(s.up) + '</td><td>' + pct(s.ownUp) + '</td><td>' + pct(s.ada) + '</td>' +
        '<td>' + signed((s.govd - s.govb) / s.govb, function (v) { return pct(v, 1); }) + '</td></tr>';
    });
    $('cmp').innerHTML = html + '</tbody>';
    var any = all.full_r0 || all.endo_q27;
    if (any) {
      var s1 = DLS.summary(any);
      $('cmp-note').textContent = 'Firm owners: the ' + pct(s1.own, 1) + ' of households that own a firm. Households better off: income per person higher with DL than without in the last snapshot.';
    }
    highlightTableRow();
  }
  function highlightTableRow() {
    document.querySelectorAll('#cmp tr[data-k]').forEach(function (tr) { tr.className = tr.getAttribute('data-k') === key() ? 'cur' : ''; });
  }
  function loadAllForTable() {
    var keys = DLS.KEYS.slice();
    (function next() {
      if (!keys.length) { fillTable(); return; }
      var k = keys.shift();
      DLS.load(k).then(function (t) { all[k] = t; fillTable(); next(); }, function () { next(); });
    })();
  }

  /* ---------- guided tour ---------- */
  var STEPS = [
    {
      set: { world: 'base', pos: 0, play: true, follow: null, zoom: -1 },
      text: function () { return 'This is Tuvalu inside the simulator. Each dot along the bottom is one of its ' + T.x.nh.toLocaleString('en') + ' households, in ten columns from the poorest tenth to the richest. Above them are the firms, grouped by sector, and the State. The dashed frame is the border: aid, licence fees and money from relatives come in across it, and imports go out.'; }
    },
    {
      set: { world: 'base', play: true },
      text: function () { return 'The grey specks are money: wages, purchases, imports, licence fees. The red ones are profit, paid to whoever owns each firm. Without DL a firm has one owner, so the red runs from the firms to a few households, most of them on the right.'; }
    },
    {
      set: { world: 'dl', pos: 0, play: true },
      text: function () { return 'Now the same weeks with DL. At first only some adults and firms use it; others join as the people they buy from and work for do. Each red ring is a buyer and a firm trading for the first time and swapping a share. Hollow households are not on DL yet. Watch the red spread to the left.'; }
    },
    {
      set: { world: 'diff', pos: 'end', play: false },
      text: function () {
        var s = DLS.summary(T);
        return 'Two years on. Red households are better off with DL than without, blue ones worse off: ' + pct(s.up) + ' are better off. Inequality of income goes from ' + s.gb.toFixed(2) + ' to ' + s.gd.toFixed(2) + ' (Gini). What the owners of firms lose is what everyone else gains. Output does not change in this model; the costs section explains why and what a growth model says.';
      }
    },
    {
      set: { world: 'dl' },
      text: function () { return 'Now try it yourself. Switch the world, the adoption path or the reserve above. Click a sector to look inside it, or follow one of eleven accounts below the map.'; }
    }
  ];
  var step = 0;
  function showStep(n) {
    step = Math.max(0, Math.min(STEPS.length - 1, n));
    var st = STEPS[step], o = st.set;
    if (o.zoom !== undefined && S.zoom !== o.zoom) zoom(o.zoom);
    if (o.follow !== undefined) follow(o.follow);
    if (o.world) setWorld(o.world);
    if (o.pos !== undefined) seek(o.pos === 'end' ? T.frames.length - 1 : o.pos);
    if (o.play !== undefined) S.playing = o.play && !reduced;
    $('g-n').textContent = ['i.', 'ii.', 'iii.', 'iv.', 'v.'][step];
    $('g-t').textContent = st.text();
    $('g-prev').disabled = step === 0;
    $('g-next').textContent = step === STEPS.length - 1 ? 'done' : 'next';
    syncControls();
  }
  function bindGuide() {
    $('g-prev').addEventListener('click', function () { showStep(step - 1); });
    $('g-next').addEventListener('click', function () { if (step === STEPS.length - 1) $('guide').hidden = true; else showStep(step + 1); });
    $('g-skip').addEventListener('click', function () { $('guide').hidden = true; });
  }

  /* ---------- main loop ---------- */
  var lastNow = 0, lastFi = -1;
  function tick(now) {
    var dt = Math.min(0.1, (now - (lastNow || now)) / 1000);
    lastNow = now;
    if (T) {
      if (S.playing) {
        S.pos += dt * S.speed / SEC_PER_WEEK;
        if (S.pos >= T.frames.length - 1) { S.pos = T.frames.length - 1; S.playing = false; syncControls(); }
        map.setPosQuiet(S.pos);
      }
      var f = fi();
      if (f !== lastFi) { lastFi = f; updateReadouts(); updateStory(); if (S.zoom >= 0) updateSectorPanel(); }
      map.render(now);
      drawTimeline();
    }
    requestAnimationFrame(tick);
  }

  function init() {
    // Sector panel and zoom list, created here to keep the HTML readable.
    var panel = document.createElement('div');
    panel.id = 'secpanel'; panel.className = 'secpanel'; panel.hidden = true; panel.setAttribute('aria-live', 'polite');
    $('stage').appendChild(panel);
    map = DLMap.create($('cv'), { nameOf: function (r) { return nameOf(r); } });
    bind(); bindGuide(); syncControls();
    var params = new URLSearchParams(location.search);
    if (params.get('adopt')) S.adopt = params.get('adopt');
    if (params.get('res')) S.res = params.get('res');
    if (params.get('world')) S.world = params.get('world');
    var k = key();
    $('loading').style.display = 'flex';
    DLS.load(k).then(function (t) {
      all[k] = t; T = t;
      $('loading').style.display = 'none';
      $('scrub').max = String(T.frames.length - 1);
      map.setTrace(T);
      map.set({ world: S.world, pos: 0 });
      buildZoomList();
      drawTimelineBase(); fillWho(); fillTable();
      if (params.get('pos')) seek(params.get('pos') === 'end' ? T.frames.length - 1 : +params.get('pos'));
      if (params.get('follow')) follow(params.get('follow'));
      if (params.get('zoom')) zoom(+params.get('zoom'));
      if (params.get('tour') === '0') $('guide').hidden = true;
      else if (params.get('step')) showStep(+params.get('step'));
      else showStep(0);
      if (params.get('play') === '0') { S.playing = false; syncControls(); }
      updateReadouts(); updateStory();
      setTimeout(loadAllForTable, 400);
      requestAnimationFrame(tick);
    }).catch(function (err) { $('loading').textContent = 'Could not load the simulation: ' + err.message; });
  }
  function buildZoomList() {
    var wrap = document.createElement('div');
    wrap.className = 'zoomlist'; wrap.setAttribute('role', 'group'); wrap.setAttribute('aria-label', 'Look inside a sector');
    var h = '<span>look inside</span>';
    for (var k = 0; k < T.x.K; k++) h += '<button class="opt" type="button" data-zoom="' + k + '" aria-pressed="false">' + map.sectorName(k) + '</button>';
    wrap.innerHTML = h;
    $('stage').parentNode.insertBefore(wrap, $('stage').nextSibling);
    wrap.querySelectorAll('[data-zoom]').forEach(function (b) {
      b.addEventListener('click', function () { var k = +b.getAttribute('data-zoom'); zoom(S.zoom === k ? -1 : k); });
    });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', init); else init();
})();
