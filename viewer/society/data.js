/* Loads and prepares the economia.rs traces for viewer/index.html.
   Each trace ships as society/data/<key>.js, a classic script that leaves gzip+base64 in window.DL_TRACES[key]
   (fetch is blocked on file://). Keys: {full,endo,stall}_{r0,q27}. */
(function () {
  'use strict';
  var cache = {};
  var KEYS = ['full_r0', 'full_q27', 'endo_r0', 'endo_q27', 'stall_r0', 'stall_q27'];

  function inject(key) {
    return new Promise(function (ok, fail) {
      if (window.DL_TRACES && window.DL_TRACES[key]) return ok();
      var s = document.createElement('script');
      s.src = 'society/data/' + key + '.js';
      s.onload = function () { ok(); };
      s.onerror = function () { fail(new Error('missing ' + key)); };
      document.head.appendChild(s);
    });
  }

  function gunzip(b64) {
    var bin = atob(b64);
    var u8 = new Uint8Array(bin.length);
    for (var i = 0; i < bin.length; i++) u8[i] = bin.charCodeAt(i);
    var stream = new Blob([u8]).stream().pipeThrough(new DecompressionStream('gzip'));
    return new Response(stream).text();
  }

  /* Derived, static structures used by the map and the readouts. */
  function prepare(t) {
    var m = t.meta, K = m.kinds.length, C = m.classes.length;
    var nh = m.hh.size.length, na = m.adults.hh.length, nb = m.biz.kind.length;
    var cls = { G: C - 3, X: C - 2, O: C - 1 };
    // Persons and households per tenth.
    var decPersons = new Float64Array(10), decHH = new Float64Array(10);
    var hhByDec = [];
    for (var d = 0; d < 10; d++) hhByDec.push([]);
    for (var h = 0; h < nh; h++) {
      var dd = m.hh.dec[h];
      decPersons[dd] += m.hh.size[h];
      decHH[dd] += 1;
      hhByDec[dd].push(h);
    }
    // Sort households within a tenth by their pre-profit income in the first snapshot, so columns read bottom→top.
    var first = t.hh[0];
    if (first) hhByDec.forEach(function (arr) { arr.sort(function (a, b) { return first.b[a] - first.b[b]; }); });
    // Annual wages by payer → tenth: payers are sectors 0..K-1 and the State (index K).
    var wagesTo = [];
    for (var p = 0; p <= K; p++) wagesTo.push(new Float64Array(10));
    var hhOwner = new Uint8Array(nh);
    for (var a = 0; a < na; a++) {
      var e = m.adults.emp[a], w = m.adults.wage[a], dec = m.hh.dec[m.adults.hh[a]];
      if (e === -2) wagesTo[K][dec] += w;
      else if (e >= 0) wagesTo[m.biz.kind[e]][dec] += w;
    }
    for (var b = 0; b < nb; b++) {
      var o = m.biz.owner[b];
      if (o >= 0) hhOwner[m.adults.hh[o]] = 1;
    }
    var remitTo = new Float64Array(10);
    for (h = 0; h < nh; h++) remitTo[m.hh.dec[h]] += (m.hh.remit ? m.hh.remit[h] : 0);
    // Businesses per sector, ordered by size.
    var bizBySec = [];
    for (var k = 0; k < K; k++) bizBySec.push([]);
    for (b = 0; b < nb; b++) bizBySec[m.biz.kind[b]].push(b);
    bizBySec.forEach(function (arr) { arr.sort(function (x, y) { return m.biz.pop[y] - m.biz.pop[x]; }); });
    var follow = {};
    m.follow.forEach(function (f, i) { follow[f.role] = { ref: f.ref, ix: i }; });
    var sampleIx = {};
    m.sample.forEach(function (r, i) { sampleIx[r] = i; });
    // Households with an index into hh snapshots by frame.
    var hhAt = [];
    var si = 0;
    t.frames.forEach(function (fr, i) {
      while (si + 1 < t.hh.length && t.hh[si + 1].d <= fr.d) si++;
      hhAt.push(si);
    });
    t.x = {
      K: K, C: C, cls: cls, nh: nh, na: na, nb: nb, decPersons: decPersons, decHH: decHH, hhByDec: hhByDec,
      wagesTo: wagesTo, remitTo: remitTo, hhOwner: hhOwner, bizBySec: bizBySec, follow: follow, sampleIx: sampleIx, hhAt: hhAt
    };
    return t;
  }

  function load(key) {
    if (cache[key]) return cache[key];
    cache[key] = inject(key)
      .then(function () { return gunzip(window.DL_TRACES[key]); })
      .then(function (txt) {
        delete window.DL_TRACES[key];
        return prepare(JSON.parse(txt));
      });
    cache[key].catch(function () { delete cache[key]; });
    return cache[key];
  }

  /* Summary over the last month (last four frames) of a run. */
  function summary(t) {
    var F = t.frames, n = Math.min(4, F.length), s = {};
    var keys = ['gb', 'gd', 'mb', 'md', 'pvb', 'pvd', 'ogb', 'ogd', 'osb', 'osd', 'leak', 'gdp'];
    keys.forEach(function (k) { s[k] = 0; });
    s.govb = 0; s.govd = 0; s.ada = 0;
    for (var i = F.length - n; i < F.length; i++) {
      keys.forEach(function (k) { s[k] += F[i][k] / n; });
      s.govb += F[i].gov[0] / n; s.govd += F[i].gov[1] / n; s.ada += F[i].ad[0] / n;
    }
    // Households better off in the last snapshot, overall and among business-owning households.
    var H = t.hh[t.hh.length - 1], up = 0, own = 0, ownUp = 0, nh = H.b.length;
    for (var h = 0; h < nh; h++) {
      var g = H.dl[h] > H.b[h] + 0.5;
      if (g) up++;
      if (t.x.hhOwner[h]) { own++; if (g) ownUp++; }
    }
    s.up = up / nh; s.own = own / nh; s.ownUp = own ? ownUp / own : 0;
    return s;
  }

  window.DLS = { KEYS: KEYS, load: load, summary: summary };
})();
