/* Canvas map of the simulated society: the State, sector clusters, households by tenth, the outside world on the border,
   money (ink) and ownership income (red) moving between them. No dependencies. */
(function () {
  'use strict';

  var SECTOR_NAMES = {
    almacen: 'shops', servicios: 'services', construccion: 'building', transporte: 'transport',
    pesca_local: 'local fishing', empresas_publicas: 'public firms'
  };
  var EXT_NAMES = ['foreign fishing fleets', '.tv domain', 'trust fund', 'donors', 'diaspora'];
  var GOLD = Math.PI * (3 - Math.sqrt(5));
  var MAXP = 2600;

  function css(name) { return getComputedStyle(document.documentElement).getPropertyValue(name).trim(); }
  function rgb(hex) {
    var h = hex.replace('#', '');
    if (h.length === 3) h = h.split('').map(function (c) { return c + c; }).join('');
    return [parseInt(h.slice(0, 2), 16), parseInt(h.slice(2, 4), 16), parseInt(h.slice(4, 6), 16)];
  }
  function rgba(c, a) { return 'rgba(' + c[0] + ',' + c[1] + ',' + c[2] + ',' + a.toFixed(3) + ')'; }
  function mix(a, b, t) { return [Math.round(a[0] + (b[0] - a[0]) * t), Math.round(a[1] + (b[1] - a[1]) * t), Math.round(a[2] + (b[2] - a[2]) * t)]; }

  function create(canvas, opt) {
    var ctx = canvas.getContext('2d');
    var stat = document.createElement('canvas');
    var sctx = stat.getContext('2d');
    var dpr = 1, W = 0, H = 0;
    var T = null, L = null;
    var col = {};
    var reduced = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
    var st = { pos: 0, world: 'dl', zoom: -1, focus: null, hover: null, pinned: null };
    var cam = { s: 1, tx: 0, ty: 0 }, camTo = { s: 1, tx: 0, ty: 0 };
    var dirty = true, edges = [], edgeFrame = -1, edgeWorld = '';
    // Particle pool.
    var P = {
      n: 0, x0: new Float32Array(MAXP), y0: new Float32Array(MAXP), cx: new Float32Array(MAXP), cy: new Float32Array(MAXP),
      x1: new Float32Array(MAXP), y1: new Float32Array(MAXP), t: new Float32Array(MAXP), dur: new Float32Array(MAXP), red: new Uint8Array(MAXP)
    };
    var sparks = [];
    var perDot = 1;
    var lastT = 0;
    var perf = { n: 0, sum: 0, max: 0 };
    window.__mapPerf = perf;

    function readColors() {
      ['paper', 'ink', 'soft', 'rule', 'rule2', 'red', 'hl', 'slate'].forEach(function (k) { col[k] = rgb(css('--' + k) || '#000'); });
      dirty = true;
    }
    readColors();
    if (window.matchMedia) {
      var mq = window.matchMedia('(prefers-color-scheme: dark)');
      if (mq.addEventListener) mq.addEventListener('change', readColors);
    }

    /* ---------- layout ---------- */
    function layout() {
      var t = T, m = t.meta, x = t.x, K = x.K;
      var mob = W < 640;
      var pad = mob ? 10 : 24;
      var bx0 = pad, bx1 = W - pad, by0 = pad + 10;
      var lay = { mob: mob, bx0: bx0, bx1: bx1, by0: by0 };
      var stateY = by0 + (mob ? 52 : 62);
      lay.state = [W / 2, stateY];
      // Sector clusters.
      var sp = mob ? 6.2 : 8.2;
      var maxPop = 0;
      for (var b = 0; b < x.nb; b++) maxPop = Math.max(maxPop, m.biz.pop[b]);
      var rads = x.bizBySec.map(function (arr) { return sp * 0.6 * Math.sqrt(arr.length + 1) + 8; });
      var maxR = Math.max.apply(null, rads);
      var perRow = mob ? 3 : K;
      var rowsS = Math.ceil(K / perRow);
      var secTop = stateY + (mob ? 46 : 56);
      var rowH = maxR * 2 + (mob ? 34 : 30);
      lay.sec = [];
      for (var k = 0; k < K; k++) {
        var r = Math.floor(k / perRow), c = k % perRow, nIn = Math.min(perRow, K - r * perRow);
        var span = (bx1 - bx0) - (mob ? 40 : 150);
        var cx = W / 2 + (c - (nIn - 1) / 2) * (span / nIn);
        var cy = secTop + r * rowH + maxR;
        lay.sec.push({ x: cx, y: cy, r: rads[k], name: SECTOR_NAMES[m.kinds[k].name] || m.kinds[k].name });
      }
      var secBottom = secTop + rowsS * rowH;
      lay.bizX = new Float32Array(x.nb); lay.bizY = new Float32Array(x.nb); lay.bizR = new Float32Array(x.nb);
      x.bizBySec.forEach(function (arr, k) {
        var s = lay.sec[k];
        arr.forEach(function (bi, i) {
          var rr = sp * 0.6 * Math.sqrt(i + 0.5), a = i * GOLD;
          lay.bizX[bi] = s.x + rr * Math.cos(a);
          lay.bizY[bi] = s.y + rr * Math.sin(a);
          lay.bizR[bi] = Math.max(1.4, Math.min(sp * 0.48, (mob ? 1.2 : 1.6) + (mob ? 2.6 : 3.6) * Math.sqrt(m.biz.pop[bi] / maxPop)));
        });
      });
      // Households: ten columns, each sorted bottom (poorest) to top.
      var gx = mob ? 2 : 8;
      var inner = bx1 - bx0 - (mob ? 8 : 40);
      var colW = inner / 10;
      var maxN = 0;
      x.hhByDec.forEach(function (a) { maxN = Math.max(maxN, a.length); });
      var step = Math.max(2.9, Math.min(7.4, Math.sqrt((colW - gx) * (colW - gx) / maxN * 1.6)));
      var cols = Math.max(1, Math.floor((colW - gx) / step));
      while (cols * step > colW - gx && cols > 1) cols--;
      var rows = Math.ceil(maxN / cols);
      var hhTop = secBottom + (mob ? 46 : 60);
      var hhBot = hhTop + rows * step;
      lay.hh = { top: hhTop, bot: hhBot, step: step, cols: cols, colW: colW, x0: bx0 + (mob ? 4 : 20), r: step * 0.36 };
      lay.hhX = new Float32Array(x.nh); lay.hhY = new Float32Array(x.nh);
      lay.decX = [];
      x.hhByDec.forEach(function (arr, d) {
        var left = lay.hh.x0 + d * colW + (colW - cols * step) / 2;
        lay.decX.push(left + cols * step / 2);
        arr.forEach(function (h, i) {
          lay.hhX[h] = left + (i % cols) * step + step / 2;
          lay.hhY[h] = hhBot - Math.floor(i / cols) * step - step / 2;
        });
      });
      H = Math.round(hhBot + (mob ? 40 : 46) + pad);
      lay.by1 = H - pad;
      // External anchors on the border.
      var ext = [];
      ext[0] = [bx0 + (bx1 - bx0) * 0.12, by0];
      ext[1] = [bx0 + (bx1 - bx0) * 0.30, by0];
      ext[2] = [bx0 + (bx1 - bx0) * 0.70, by0];
      ext[3] = [bx0 + (bx1 - bx0) * 0.88, by0];
      ext[4] = mob ? [bx1, hhTop - 24] : [bx1, (hhTop + hhBot) / 2];
      for (k = 0; k < K; k++) ext[5 + k] = [lay.sec[k].x < W / 2 ? bx0 : bx1, lay.sec[k].y + (k % 2 ? 10 : -10)];
      lay.ext = ext;
      return lay;
    }

    function resize() {
      if (!T) return;
      var w = canvas.parentNode.clientWidth;
      dpr = Math.min(2, window.devicePixelRatio || 1);
      W = w;
      L = layout();
      canvas.style.height = H + 'px';
      canvas.width = Math.round(W * dpr); canvas.height = Math.round(H * dpr);
      stat.width = canvas.width; stat.height = canvas.height;
      P.n = 0; sparks.length = 0;
      if (st.zoom >= 0) zoomTo(st.zoom, true); else { cam = { s: 1, tx: 0, ty: 0 }; camTo = { s: 1, tx: 0, ty: 0 }; }
      calibrate();
      edgeFrame = -1;
      dirty = true;
    }

    /* ---------- helpers ---------- */
    function sx(x) { return x * cam.s + cam.tx; }
    function sy(y) { return y * cam.s + cam.ty; }
    function frameIx() { return Math.max(0, Math.min(T.frames.length - 1, Math.floor(st.pos))); }
    function refPos(ref) {
      if (!ref) return null;
      var c = ref[0], i = +ref.slice(1);
      if (c === 'a') { var h = T.meta.adults.hh[i]; return [L.hhX[h], L.hhY[h]]; }
      if (c === 'b') return [L.bizX[i], L.bizY[i]];
      if (c === 'g') return L.state;
      if (c === 'x') return L.ext[i] || L.ext[0];
      return null;
    }
    function hhSnap() { return T.hh[T.x.hhAt[frameIx()]]; }

    /* Annual amount represented by one moving dot, fixed for the session per layout width. */
    function calibrate() {
      var fr = T.frames[Math.min(T.frames.length - 1, 8)];
      var tot = 0, an = fr.an;
      for (var i = 0; i < fr.buy.length; i++) tot += fr.buy[i] * an;
      var s = T.meta.static;
      tot += s.wages + s.wages_gov + s.fishing + s.dottv + s.trust + s.grants + s.remit;
      var target = L.mob ? 170 : 330; // dots spawned per second
      var raw = tot / target;
      var mag = Math.pow(10, Math.floor(Math.log10(raw)));
      var f = raw / mag;
      perDot = (f < 1.5 ? 1 : f < 3.5 ? 2 : f < 7.5 ? 5 : 10) * mag;
    }

    /* Flow edges for the current frame and world: {a:[kind,i], b:[kind,i], amt (annual), red} */
    function buildEdges() {
      var fi = frameIx(), fr = T.frames[fi], m = T.meta, x = T.x, K = x.K, C = x.C, an = fr.an;
      var E = [];
      function add(a, b, amt, red) { if (amt > 0) E.push({ a: a, b: b, amt: amt, red: red, acc: Math.random() }); }
      // Purchases by tenth and by the State.
      for (var c = 0; c < C; c++) {
        var from = c < 10 ? ['d', c] : c === x.cls.G ? ['g', 0] : c < 10 + K ? ['s', c - 10] : null;
        if (!from) continue;
        for (var k = 0; k < K; k++) add(from, ['s', k], fr.buy[c * K + k] * an, 0);
      }
      for (k = 0; k < K; k++) add(['s', k], ['x', 5 + k], fr.sec[k * 9 + 1] * an, 0);
      for (k = 0; k <= K; k++) for (var d = 0; d < 10; d++) add(k < K ? ['s', k] : ['g', 0], ['d', d], x.wagesTo[k][d], 0);
      var s = m.static;
      add(['x', 0], ['g', 0], s.fishing, 0); add(['x', 1], ['g', 0], s.dottv, 0);
      add(['x', 2], ['g', 0], s.trust, 0); add(['x', 3], ['g', 0], s.grants, 0);
      for (d = 0; d < 10; d++) add(['x', 4], ['d', d], x.remitTo[d], 0);
      // Profit to owners.
      function dest(c) { return c < 10 ? ['d', c] : c < 10 + K ? ['s', c - 10] : c === x.cls.G ? ['g', 0] : c === x.cls.X ? ['xs', 0] : null; }
      if (st.world === 'base') {
        for (k = 0; k < K; k++) for (c = 0; c < C; c++) { var to = dest(c); if (to) add(['s', k], to, fr.bpf[k * C + c] * an, 1); }
      } else {
        var ns = m.src.length;
        for (var sI = 0; sI < ns; sI++) {
          var nm = m.src[sI], src = sI < K ? ['s', sI] : nm === 'G' ? ['g', 0] : nm === 'X' ? ['x', 2] : null;
          if (!src) continue;
          for (c = 0; c < C; c++) {
            to = dest(c);
            if (!to) continue;
            var v = fr.cas[sI * C + c] + (sI < K ? fr.dir[sI * C + c] : 0);
            add(src, to, v * an, 1);
          }
        }
      }
      edges = E; edgeFrame = fi; edgeWorld = st.world;
    }

    function pick(a) {
      var x = T.x;
      if (a[0] === 'd') { var arr = x.hhByDec[a[1]], h = arr[(Math.random() * arr.length) | 0]; return [L.hhX[h], L.hhY[h]]; }
      if (a[0] === 's') {
        var bs = x.bizBySec[a[1]];
        if (!bs.length) return [L.sec[a[1]].x, L.sec[a[1]].y];
        // Bias toward larger firms.
        var i = Math.floor(Math.pow(Math.random(), 1.8) * bs.length);
        return [L.bizX[bs[i]], L.bizY[bs[i]]];
      }
      if (a[0] === 'g') return [L.state[0] + (Math.random() - 0.5) * 8, L.state[1] + (Math.random() - 0.5) * 8];
      if (a[0] === 'x') return L.ext[a[1]] || L.ext[0];
      if (a[0] === 'xs') return L.ext[5 + ((Math.random() * T.x.K) | 0)];
      return [0, 0];
    }

    function spawn(e) {
      if (P.n >= MAXP) return;
      var p0 = pick(e.a), p1 = pick(e.b), i = P.n++;
      var dx = p1[0] - p0[0], dy = p1[1] - p0[1], len = Math.sqrt(dx * dx + dy * dy) || 1;
      var bend = (e.red ? -0.22 : 0.16) * len * (0.7 + Math.random() * 0.6);
      P.x0[i] = p0[0]; P.y0[i] = p0[1]; P.x1[i] = p1[0]; P.y1[i] = p1[1];
      P.cx[i] = (p0[0] + p1[0]) / 2 - dy / len * bend; P.cy[i] = (p0[1] + p1[1]) / 2 + dx / len * bend;
      P.t[i] = 0; P.dur[i] = 1.1 + len / 520 + Math.random() * 0.3; P.red[i] = e.red;
    }

    /* ---------- static layer ---------- */
    function drawStatic() {
      var c = sctx, fi = frameIx(), fr = T.frames[fi], m = T.meta, x = T.x, K = x.K, s = cam.s;
      c.setTransform(dpr, 0, 0, dpr, 0, 0);
      c.clearRect(0, 0, W, H);
      var mono = '"IBM Plex Mono", ui-monospace, monospace';
      // Border of the island economy.
      c.strokeStyle = rgba(col.rule, 1); c.lineWidth = 1; c.setLineDash([3, 4]);
      c.strokeRect(sx(L.bx0), sy(L.by0), (L.bx1 - L.bx0) * s, (L.by1 - L.by0) * s);
      c.setLineDash([]);
      c.font = '11px ' + mono; c.fillStyle = rgba(col.soft, 1); c.textBaseline = 'middle';
      // External labels.
      c.textAlign = 'center';
      var shortN = ['fleets', '.tv', 'trust fund', 'donors'];
      for (var e = 0; e < 4; e++) labelOnBorder(c, L.mob ? shortN[e] : EXT_NAMES[e], sx(L.ext[e][0]), sy(L.ext[e][1]));
      if (L.mob) { c.textAlign = 'right'; paperBox(c, 'diaspora', sx(L.ext[4][0]) - 34, sy(L.ext[4][1])); }
      else { c.save(); c.translate(sx(L.ext[4][0]) + 10, sy(L.ext[4][1])); c.rotate(Math.PI / 2); paperBox(c, 'diaspora', 0, 0); c.restore(); }
      c.save(); c.translate(sx(L.bx0) - (L.mob ? -6 : 10), sy(L.sec[0].y)); c.rotate(-Math.PI / 2);
      paperBox(c, 'suppliers abroad', 0, 0); c.restore();
      c.save(); c.translate(sx(L.bx1) + (L.mob ? -6 : 10), sy(L.sec[K - 1].y)); c.rotate(Math.PI / 2);
      paperBox(c, 'suppliers abroad', 0, 0); c.restore();
      c.textAlign = 'left';
      c.fillStyle = rgba(col.soft, 1);
      c.fillText(L.mob ? 'outside' : 'outside Tuvalu', sx(L.bx0) + 6, sy(L.by1) - 9);

      // Sampled ownership graph (with DL).
      var snapG = graphSnap();
      if (st.world !== 'base' && snapG && !reduced) drawGraph(c, snapG, st.zoom >= 0 ? 0.34 : 0.07);
      if (reduced) drawFlowLines(c);

      // The State.
      var gx = sx(L.state[0]), gy = sy(L.state[1]);
      var gOn = fr.ad[2] > 0.5 && st.world !== 'base';
      c.fillStyle = rgba(col.ink, 1);
      var gs = 7 * Math.min(1.6, Math.sqrt(s));
      c.fillRect(gx - gs, gy - gs, gs * 2, gs * 2);
      if (gOn) { c.strokeStyle = rgba(col.red, 1); c.lineWidth = 1.5; c.strokeRect(gx - gs - 3.5, gy - gs - 3.5, gs * 2 + 7, gs * 2 + 7); }
      c.font = (L.mob ? '15px' : '17px') + ' Newsreader, Georgia, serif';
      c.fillStyle = rgba(col.ink, 1); c.textAlign = 'left';
      c.fillText('the State', gx + gs + 9, gy);

      // Sectors.
      for (var k = 0; k < K; k++) {
        var S = L.sec[k], adopt = fr.sec[k * 9 + 6];
        var on = st.world !== 'base';
        x.bizBySec[k].forEach(function (bi, i) {
          var r = L.bizR[bi] * Math.min(2.2, Math.sqrt(s)), bx = sx(L.bizX[bi]), by = sy(L.bizY[bi]);
          c.beginPath(); c.arc(bx, by, r, 0, 6.2832);
          // Firms listed by size; we only know the share on DL per sector, so shade that share of the dots.
          var isOn = on && (i + 0.5) / x.bizBySec[k].length <= adopt;
          if (isOn || !on) { c.fillStyle = rgba(col.ink, 0.82); c.fill(); }
          else { c.strokeStyle = rgba(col.ink, 0.7); c.lineWidth = 1; c.stroke(); }
        });
        c.font = (L.mob ? '14px' : '16px') + ' Newsreader, Georgia, serif';
        c.textAlign = 'center'; c.textBaseline = 'top';
        var ly = sy(S.y + S.r) + 6;
        c.fillStyle = rgba(st.zoom === k ? col.red : col.ink, 1);
        c.fillText(S.name, sx(S.x), ly);
        c.font = '10.5px ' + mono; c.fillStyle = rgba(col.soft, 1);
        c.fillText(x.bizBySec[k].length + (x.bizBySec[k].length === 1 ? ' firm' : ' firms'), sx(S.x), ly + (L.mob ? 16 : 19));
        c.textBaseline = 'middle';
      }

      // Households.
      var snap = hhSnap();
      var r = L.hh.r * Math.min(2.4, Math.sqrt(s));
      drawHouseholds(c, snap, r);
      // Labels under the tenths.
      c.font = '10.5px ' + mono; c.fillStyle = rgba(col.soft, 1); c.textAlign = 'center'; c.textBaseline = 'top';
      var ord = ['1st', '2nd', '3rd', '4th', '5th', '6th', '7th', '8th', '9th', '10th'];
      for (var d = 0; d < 10; d++) {
        if (L.mob && d % 3 !== 0 && d !== 9) continue;
        c.fillText(ord[d], sx(L.decX[d]), sy(L.hh.bot) + 7);
      }
      c.textAlign = 'left';
      c.font = (L.mob ? '13px' : '15px') + ' Newsreader, Georgia, serif';
      c.fillStyle = rgba(col.ink, 1);
      var cap = L.mob ? 'households by income' : 'households, in tenths by income before profits: poorest on the left';
      c.fillText(cap, sx(L.hh.x0), sy(L.hh.top) - 24);
      c.textAlign = 'right'; c.font = '10.5px ' + mono; c.fillStyle = rgba(col.soft, 1);
      if (!L.mob) c.fillText(st.world === 'diff' ? 'colour: change with DL' : 'darker: higher income per person', sx(L.bx1) - 20, sy(L.hh.top) - 24 + 2);
      c.textBaseline = 'middle';

      // Followed account.
      if (st.focus) drawFocus(c, st.focus);
      if (st.pinned && st.pinned !== st.focus) drawFocus(c, st.pinned, true);
      dirty = false;
    }

    function labelOnBorder(c, txt, x, y) {
      var w = c.measureText(txt).width + 10;
      c.fillStyle = rgba(col.paper, 1); c.fillRect(x - w / 2, y - 8, w, 16);
      c.fillStyle = rgba(col.soft, 1); c.fillText(txt, x, y);
      c.fillStyle = rgba(col.ink, 1); c.fillRect(x - 1.5, y + 7, 3, 3);
    }
    function paperBox(c, txt, x, y) {
      c.textAlign = 'center';
      var w = c.measureText(txt).width + 10;
      c.fillStyle = rgba(col.paper, 1); c.fillRect(x - w / 2, y - 8, w, 16);
      c.fillStyle = rgba(col.soft, 1); c.fillText(txt, x, y);
    }

    function hhIncome(snap, h) { return st.world === 'base' ? snap.b[h] : snap.dl[h]; }
    function drawHouseholds(c, snap, r) {
      var x = T.x, nh = x.nh, diff = st.world === 'diff', base = st.world === 'base';
      // Bucket by colour to batch paths.
      var buckets = {};
      var lo = Math.log(1500), hi = Math.log(40000);
      for (var h = 0; h < nh; h++) {
        var key, hollow = !base && snap.on[h] === '0';
        if (diff) {
          var b = snap.b[h], g = b > 0 ? (snap.dl[h] - b) / b : 0;
          if (Math.abs(g) < 0.005) key = 'n';
          else if (g > 0) key = 'r' + Math.min(5, Math.ceil(g / 0.08));
          else key = 's' + Math.min(5, Math.ceil(-g / 0.04));
        } else {
          var v = Math.log(Math.max(1, hhIncome(snap, h)));
          key = 'i' + Math.max(0, Math.min(7, Math.round((v - lo) / (hi - lo) * 7)));
        }
        key += hollow ? 'h' : 'f';
        (buckets[key] || (buckets[key] = [])).push(h);
      }
      Object.keys(buckets).forEach(function (key) {
        var arr = buckets[key], t = key[0], lvl = +key.slice(1, -1) || 0, hollow = key[key.length - 1] === 'h';
        var color;
        if (t === 'n') color = rgba(col.soft, 0.45);
        else if (t === 'r') color = rgba(col.red, 0.25 + lvl * 0.15);
        else if (t === 's') color = rgba(col.slate, 0.25 + lvl * 0.15);
        else color = rgba(col.ink, 0.14 + lvl * 0.11);
        c.beginPath();
        for (var i = 0; i < arr.length; i++) {
          var hx = sx(L.hhX[arr[i]]), hy = sy(L.hhY[arr[i]]);
          c.moveTo(hx + r, hy); c.arc(hx, hy, hollow ? r * 0.85 : r, 0, 6.2832);
        }
        if (hollow) { c.strokeStyle = color; c.lineWidth = 0.9; c.stroke(); }
        else { c.fillStyle = color; c.fill(); }
      });
    }

    function graphSnap() {
      if (!T.graphs.length) return null;
      var d = T.frames[frameIx()].d, g = T.graphs[0];
      for (var i = 0; i < T.graphs.length; i++) if (T.graphs[i].d <= d) g = T.graphs[i];
      return g;
    }
    function drawGraph(c, g, alpha) {
      var sm = T.meta.sample, z = st.zoom, bySec = z >= 0 ? T.meta.biz.kind : null;
      c.lineWidth = 0.7;
      c.strokeStyle = rgba(col.red, alpha);
      c.beginPath();
      for (var i = 0; i < g.e.length; i++) {
        var e = g.e[i], ra = sm[e[0]], rb = sm[e[1]];
        if (z >= 0) {
          var inA = ra[0] === 'b' && bySec[+ra.slice(1)] === z, inB = rb[0] === 'b' && bySec[+rb.slice(1)] === z;
          if (!inA && !inB) continue;
        }
        var pa = refPos(ra), pb = refPos(rb);
        if (!pa || !pb) continue;
        c.moveTo(sx(pa[0]), sy(pa[1])); c.lineTo(sx(pb[0]), sy(pb[1]));
      }
      c.stroke();
    }

    /* Reduced motion: the same flows as still curves, width by size. */
    function drawFlowLines(c) {
      if (edgeFrame !== frameIx() || edgeWorld !== st.world) buildEdges();
      var agg = {};
      edges.forEach(function (e) {
        var k = e.a.join() + '>' + e.b.join() + (e.red ? 'r' : 'i');
        if (!agg[k]) agg[k] = { a: e.a, b: e.b, amt: 0, red: e.red };
        agg[k].amt += e.amt;
      });
      var mx = 0; Object.keys(agg).forEach(function (k) { mx = Math.max(mx, agg[k].amt); });
      Object.keys(agg).forEach(function (k) {
        var e = agg[k];
        var p0 = center(e.a), p1 = center(e.b);
        var dx = p1[0] - p0[0], dy = p1[1] - p0[1], len = Math.sqrt(dx * dx + dy * dy) || 1, bend = (e.red ? -0.22 : 0.16) * len;
        c.strokeStyle = e.red ? rgba(col.red, 0.5) : rgba(col.ink, 0.16);
        c.lineWidth = Math.max(0.4, 7 * Math.sqrt(e.amt / mx));
        c.beginPath(); c.moveTo(sx(p0[0]), sy(p0[1]));
        c.quadraticCurveTo(sx((p0[0] + p1[0]) / 2 - dy / len * bend), sy((p0[1] + p1[1]) / 2 + dx / len * bend), sx(p1[0]), sy(p1[1]));
        c.stroke();
      });
    }
    function center(a) {
      if (a[0] === 'd') return [L.decX[a[1]], (L.hh.top + L.hh.bot) / 2];
      if (a[0] === 's') return [L.sec[a[1]].x, L.sec[a[1]].y];
      if (a[0] === 'g') return L.state;
      if (a[0] === 'x') return L.ext[a[1]];
      return L.ext[5];
    }

    function drawFocus(c, ref, faint) {
      var p = refPos(ref);
      if (!p) return;
      var fr = T.frames[frameIx()];
      var fx = T.x.follow, role = null;
      Object.keys(fx).forEach(function (k) { if (fx[k].ref === ref) role = k; });
      // Lines to the accounts it holds and to those who hold it.
      if (role && !faint && st.world !== 'base') {
        var f = fr.f[fx[role].ix];
        c.lineWidth = 1; c.setLineDash([2, 3]);
        (f.hold || []).forEach(function (hv) { var q = refPos(hv[0]); if (q) line(c, p, q, rgba(col.red, 0.75)); });
        (f.owners || []).forEach(function (hv) { var q = refPos(hv[0]); if (q) line(c, q, p, rgba(col.ink, 0.5)); });
        c.setLineDash([]);
      }
      var x = sx(p[0]), y = sy(p[1]);
      c.strokeStyle = rgba(col.red, faint ? 0.6 : 1); c.lineWidth = 1.6;
      c.beginPath(); c.arc(x, y, 8, 0, 6.2832); c.stroke();
      var name = opt.nameOf ? opt.nameOf(ref) : ref;
      c.font = 'italic ' + (L.mob ? '14px' : '16px') + ' Newsreader, Georgia, serif';
      var w = c.measureText(name).width;
      var lx = x + 12 + w > W - 4 ? x - 12 - w : x + 12, ly = y - 12;
      c.fillStyle = rgba(col.paper, 0.9); c.fillRect(lx - 3, ly - 10, w + 6, 19);
      c.fillStyle = rgba(col.red, 1); c.textAlign = 'left'; c.textBaseline = 'middle';
      c.fillText(name, lx, ly);
    }
    function line(c, a, b, color) {
      c.strokeStyle = color; c.beginPath(); c.moveTo(sx(a[0]), sy(a[1])); c.lineTo(sx(b[0]), sy(b[1])); c.stroke();
    }

    /* ---------- dynamic layer ---------- */
    var sparkDay = -1;
    function emitSparks(prevPos, pos) {
      if (reduced || st.world === 'base') return;
      var F = T.frames;
      var i0 = Math.floor(prevPos), i1 = Math.floor(pos);
      if (pos < prevPos || i1 - i0 > 2) return;
      for (var i = i0; i <= i1 && i < F.length; i++) {
        var fr = F[i], dPrev = i ? F[i - 1].d : 0, span = fr.d - dPrev || 1;
        var lo = i === i0 ? prevPos - i : 0, hi = i === i1 ? pos - i : 1;
        for (var j = 0; j < fr.ev.length; j++) {
          var ev = fr.ev[j], u = (ev[0] - dPrev) / span;
          if (u > lo && u <= hi) {
            var a = refPos(ev[1]), b = refPos(ev[2]);
            if (a && b && sparks.length < 24) sparks.push({ a: a, b: b, t: 0 });
          }
        }
      }
    }

    function render(now, dtSim) {
      if (!T || !W) return;
      var t0 = performance.now();
      var dt = Math.min(0.05, (now - (lastT || now)) / 1000);
      lastT = now;
      // Camera easing.
      var moving = Math.abs(cam.s - camTo.s) > 0.001 || Math.abs(cam.tx - camTo.tx) > 0.3 || Math.abs(cam.ty - camTo.ty) > 0.3;
      if (moving) {
        var k = reduced ? 1 : 1 - Math.pow(0.0015, dt);
        cam.s += (camTo.s - cam.s) * k; cam.tx += (camTo.tx - cam.tx) * k; cam.ty += (camTo.ty - cam.ty) * k;
        dirty = true;
      }
      if (edgeFrame !== frameIx() || edgeWorld !== st.world) { buildEdges(); dirty = true; }
      if (dirty) drawStatic();
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.clearRect(0, 0, canvas.width, canvas.height);
      ctx.drawImage(stat, 0, 0);
      if (reduced) { stamp(t0); return; }
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      // Spawn.
      for (var i = 0; i < edges.length; i++) {
        var e = edges[i];
        e.acc += e.amt / perDot * dt;
        while (e.acc >= 1) { e.acc -= 1; spawn(e); }
      }
      // Advance and draw particles, ink first then red on top.
      var s = cam.s, rr = Math.min(2.2, Math.sqrt(s));
      var n = 0;
      for (i = 0; i < P.n; i++) {
        P.t[i] += dt / P.dur[i];
        if (P.t[i] < 1) {
          if (n !== i) {
            P.x0[n] = P.x0[i]; P.y0[n] = P.y0[i]; P.cx[n] = P.cx[i]; P.cy[n] = P.cy[i];
            P.x1[n] = P.x1[i]; P.y1[n] = P.y1[i]; P.t[n] = P.t[i]; P.dur[n] = P.dur[i]; P.red[n] = P.red[i];
          }
          n++;
        }
      }
      P.n = n;
      for (var pass = 0; pass < 2; pass++) {
        ctx.beginPath();
        var sz = pass ? 1.9 * rr : 1.15 * rr;
        for (i = 0; i < P.n; i++) {
          if (P.red[i] !== pass) continue;
          var u = P.t[i], v = 1 - u;
          // Ease in/out along the curve.
          u = u * u * (3 - 2 * u); v = 1 - u;
          var px = v * v * P.x0[i] + 2 * v * u * P.cx[i] + u * u * P.x1[i];
          var py = v * v * P.y0[i] + 2 * v * u * P.cy[i] + u * u * P.y1[i];
          px = px * s + cam.tx; py = py * s + cam.ty;
          if (pass) { ctx.moveTo(px + sz, py); ctx.arc(px, py, sz, 0, 6.2832); }
          else ctx.rect(px - sz, py - sz, sz * 2, sz * 2);
        }
        ctx.fillStyle = pass ? rgba(col.red, 0.92) : rgba(col.ink, 0.42);
        ctx.fill();
      }
      // Sparks: a new trading pair swaps shares.
      var keep = [];
      for (i = 0; i < sparks.length; i++) {
        var sp = sparks[i];
        sp.t += dt / 1.3;
        if (sp.t >= 1) continue;
        keep.push(sp);
        var a = 1 - sp.t, R = 2.5 + sp.t * 5;
        ctx.strokeStyle = rgba(col.red, a * 0.8); ctx.lineWidth = 1;
        ctx.beginPath(); ctx.arc(sx(sp.a[0]), sy(sp.a[1]), R, 0, 6.2832); ctx.stroke();
        ctx.beginPath(); ctx.arc(sx(sp.b[0]), sy(sp.b[1]), R, 0, 6.2832); ctx.stroke();
        ctx.strokeStyle = rgba(col.red, a * 0.22); ctx.lineWidth = 0.7;
        ctx.beginPath(); ctx.moveTo(sx(sp.a[0]), sy(sp.a[1])); ctx.lineTo(sx(sp.b[0]), sy(sp.b[1])); ctx.stroke();
      }
      sparks = keep;
      stamp(t0);
    }
    function stamp(t0) {
      var d = performance.now() - t0;
      perf.n++; perf.sum += d; perf.max = Math.max(perf.max, d);
    }

    /* ---------- zoom, hit testing ---------- */
    function zoomTo(k, instant) {
      st.zoom = k;
      if (k < 0) camTo = { s: 1, tx: 0, ty: 0 };
      else {
        var S = L.sec[k];
        var s = Math.min(L.mob ? 3.2 : 3.4, Math.max(1.8, (Math.min(W, H) * 0.32) / S.r));
        camTo = { s: s, tx: (L.mob ? W / 2 : W * 0.64) - S.x * s, ty: H * (L.mob ? 0.45 : 0.42) - S.y * s };
      }
      if (instant || reduced) cam = { s: camTo.s, tx: camTo.tx, ty: camTo.ty };
      P.n = 0; sparks.length = 0;
      dirty = true;
    }

    function hit(mx, my) {
      if (!L) return null;
      var wx = (mx - cam.tx) / cam.s, wy = (my - cam.ty) / cam.s;
      // State.
      if (Math.abs(wx - L.state[0]) < 14 && Math.abs(wy - L.state[1]) < 14) return { type: 'g', ref: 'g' };
      // Businesses.
      var best = null, bd = 1e9;
      for (var b = 0; b < T.x.nb; b++) {
        var dx = wx - L.bizX[b], dy = wy - L.bizY[b], d = dx * dx + dy * dy, rr = Math.max(4, L.bizR[b] + 2) / Math.sqrt(cam.s) * 1.2;
        if (d < rr * rr && d < bd) { bd = d; best = b; }
      }
      if (best !== null) return { type: 'b', ref: 'b' + best, b: best };
      // Sector area.
      for (var k = 0; k < L.sec.length; k++) {
        var S = L.sec[k];
        if (Math.hypot(wx - S.x, wy - S.y) < S.r + 6 || (Math.abs(wx - S.x) < 40 && wy > S.y + S.r && wy < S.y + S.r + 34)) return { type: 's', k: k };
      }
      // Households.
      var hh = L.hh;
      if (wy >= hh.top - hh.step && wy <= hh.bot + 2) {
        for (var d2 = 0; d2 < 10; d2++) {
          var arr = T.x.hhByDec[d2], left = L.decX[d2] - hh.cols * hh.step / 2;
          if (wx < left || wx > left + hh.cols * hh.step) continue;
          var ci = Math.floor((wx - left) / hh.step), ri = Math.floor((hh.bot - wy) / hh.step), ix = ri * hh.cols + ci;
          if (ix >= 0 && ix < arr.length) return { type: 'h', h: arr[ix], d: d2 };
          return { type: 'd', d: d2 };
        }
      }
      // External anchors.
      for (var e = 0; e < L.ext.length; e++) {
        if (Math.hypot(wx - L.ext[e][0], wy - L.ext[e][1]) < 16) return { type: 'x', ref: 'x' + e, e: e };
      }
      return null;
    }

    return {
      setTrace: function (t) {
        var first = !T;
        T = t; P.n = 0; sparks.length = 0; edgeFrame = -1;
        if (first || !L) resize(); else { L = layout(); dirty = true; }
      },
      set: function (o) {
        var prev = st.pos;
        Object.keys(o).forEach(function (k) { st[k] = o[k]; });
        if ('pos' in o && T) emitSparks(prev, st.pos);
        if ('world' in o) { P.n = 0; sparks.length = 0; }
        dirty = true;
      },
      setPosQuiet: function (pos) {
        var prev = st.pos, fiPrev = T ? frameIx() : 0;
        st.pos = pos;
        if (T) { emitSparks(prev, pos); if (frameIx() !== fiPrev) dirty = true; }
      },
      get: function () { return st; },
      zoom: function (k) { zoomTo(k); },
      resize: resize,
      render: render,
      hit: hit,
      layout: function () { return L; },
      screenOf: function (ref) { var p = refPos(ref); return p ? [sx(p[0]), sy(p[1])] : null; },
      perDot: function () { return perDot; },
      reduced: reduced,
      sectorName: function (k) { return SECTOR_NAMES[T.meta.kinds[k].name] || T.meta.kinds[k].name; },
      extName: function (e) { return e < 5 ? EXT_NAMES[e] : 'suppliers abroad (' + (SECTOR_NAMES[T.meta.kinds[e - 5].name] || '') + ')'; }
    };
  }

  window.DLMap = { create: create, SECTOR_NAMES: SECTOR_NAMES };
})();
