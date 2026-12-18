// Interactive 2D/3D political-space chart powered by Plotly (vendored).
// Rust calls window.rzCloudRender(pointsJson, optsJson); clicking a point calls window.rzOnSelect(id).
(function () {
  const COLORS = {
    hoch: "#34d399",
    mittel: "#fbbf24",
    niedrig: "#60a5fa",
    ohne: "#94a3b8",
  };

  const AXIS_META = {
    lr: { title: "Links ↔ Rechts", low: "links", high: "rechts" },
    la: { title: "Liberal ↔ Autoritär", low: "liberal", high: "autoritär" },
    ki: {
      title: "Kollektiv ↔ Individualistisch",
      low: "kollektiv",
      high: "individualistisch",
    },
    // Confidence, which colours the core maps, is about the three core axes only, so the optional
    // axes have a colour of their own.
    ip: {
      title: "Israel / Palästina",
      low: "pro-palästinensisch",
      high: "pro-israelisch",
      color: "#c4b5fd",
    },
    ur: {
      title: "Ukraine / Russland",
      low: "russlandnah",
      high: "pro-ukrainisch",
      color: "#f9a8d4",
    },
  };

  // `lr_la`: two axes on a plane; `ip`: one axis alone, where the height only keeps the names apart.
  function modeConfig(mode) {
    const [a, b] = String(mode).split("_");
    const xKey = AXIS_META[a] ? a : "lr";
    const xAxis = AXIS_META[xKey];
    if (!b) {
      return { xKey, xAxis, color: xAxis.color, strip: true, quadrants: [] };
    }
    const yKey = AXIS_META[b] && b !== xKey ? b : xKey === "la" ? "lr" : "la";
    const yAxis = AXIS_META[yKey];
    const corner = (x, y) => ({
      x: x < 0 ? -2.52 : 2.52,
      y: y < 0 ? -2.48 : 2.48,
      text: `${x < 0 ? xAxis.low : xAxis.high} · ${y < 0 ? yAxis.low : yAxis.high}`,
      align: x < 0 ? "left" : "right",
    });
    return {
      xKey,
      yKey,
      xAxis,
      yAxis,
      color: xAxis.color || yAxis.color,
      quadrants: [corner(-1, -1), corner(1, -1), corner(-1, 1), corner(1, 1)],
    };
  }

  const STRIP_RANGE = [-2.2, 2.75]; // room for the names at the right end
  const STRIP_RANGE_COMPACT = [-2.3, 3.15]; // narrow plots need more room per character
  const stripRange = (width) =>
    width > 0 && width < COMPACT_WIDTH ? STRIP_RANGE_COMPACT : STRIP_RANGE;

  function esc(s) {
    return String(s).replace(
      /[&<>"]/g,
      (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c],
    );
  }

  function shortName(full) {
    const parts = String(full || "")
      .trim()
      .split(/\s+/);
    if (parts.length <= 1) return full;
    const last = parts[parts.length - 1];
    // Handle name particles like "zu Guttenberg", "von der Leyen", "de Masi"
    if (
      parts.length >= 3 &&
      /^(zu|von|van|de|la|der|graf)$/i.test(parts[parts.length - 2])
    ) {
      return parts[parts.length - 2] + " " + last;
    }
    return last;
  }

  // Gentle proximity nudging for continuous float coordinates (keeps distinct points exact,
  // only nudges near-identical pairs apart so markers and labels stay readable).
  function spread2D(points, xKey, yKey, spread) {
    const arr = points.map((p) => ({
      id: p.id,
      name: p.name,
      x: p.v[xKey] ?? 0,
      y: p.v[yKey] ?? 0,
    }));
    if (spread && arr.length > 1) {
      const minDist = 0.14;
      for (let iter = 0; iter < 12; iter++) {
        for (let i = 0; i < arr.length; i++) {
          for (let j = i + 1; j < arr.length; j++) {
            let dx = arr[j].x - arr[i].x;
            let dy = arr[j].y - arr[i].y;
            let d = Math.hypot(dx, dy);
            if (d < minDist) {
              if (d < 1e-4) {
                const a = ((i * 7 + j * 13) % 12) * (Math.PI / 6);
                dx = Math.cos(a) * 0.01;
                dy = Math.sin(a) * 0.01;
                d = 0.01;
              }
              const push = (minDist - d) * 0.5;
              const ux = (dx / d) * push;
              const uy = (dy / d) * push;
              arr[i].x -= ux;
              arr[i].y -= uy;
              arr[j].x += ux;
              arr[j].y += uy;
            }
          }
        }
      }
    }
    const pos = new Map();
    for (let i = 0; i < arr.length; i++) {
      // Point label away from nearest neighbor cluster
      let nx = 0,
        ny = 0,
        wsum = 0;
      for (let j = 0; j < arr.length; j++) {
        if (i === j) continue;
        const dx = arr[j].x - arr[i].x;
        const dy = arr[j].y - arr[i].y;
        const d = Math.hypot(dx, dy);
        if (d < 0.65 && d > 1e-4) {
          const w = 1 / (d * d);
          nx += (dx / d) * w;
          ny += (dy / d) * w;
          wsum += w;
        }
      }
      let textpos = "top center";
      if (wsum > 0) {
        const angle = Math.atan2(-ny, -nx);
        const deg = ((angle * 180) / Math.PI + 360) % 360;
        if (deg >= 337.5 || deg < 22.5) textpos = "middle right";
        else if (deg >= 22.5 && deg < 67.5) textpos = "top right";
        else if (deg >= 67.5 && deg < 112.5) textpos = "top center";
        else if (deg >= 112.5 && deg < 157.5) textpos = "top left";
        else if (deg >= 157.5 && deg < 202.5) textpos = "middle left";
        else if (deg >= 202.5 && deg < 247.5) textpos = "bottom left";
        else if (deg >= 247.5 && deg < 292.5) textpos = "bottom center";
        else textpos = "bottom right";
      }
      pos.set(arr[i].id, { x: arr[i].x, y: arr[i].y, textpos });
    }
    return pos;
  }

  // Places everyone at their exact value, in the row nearest to the middle where the name fits.
  function stackRows(points, key, width, labels) {
    const [lo, hi] = stripRange(width);
    const perUnit = Math.max(width - 60, 200) / (hi - lo);
    const rows = []; // per row, the x value up to which it is taken
    const row = (i) => (i % 2 ? (i + 1) / 2 : -i / 2); // 0, 1, -1, 2, -2, …
    const pos = new Map();
    const sorted = [...points].sort(
      (a, b) =>
        (a.v[key] ?? 0) - (b.v[key] ?? 0) || a.name.localeCompare(b.name, "de"),
    );
    for (const p of sorted) {
      const name = labels ? shortName(p.name).length * 6.2 + 8 : 0;
      let i = 0;
      while (rows[i] !== undefined && rows[i] > p.v[key] - 9 / perUnit) i++;
      rows[i] = p.v[key] + (9 + name) / perUnit;
      pos.set(p.id, { x: p.v[key], y: row(i), textpos: "middle right" });
    }
    return { pos, reach: Math.max(4, Math.ceil(rows.length / 2)) + 0.8 };
  }

  function spread3D(points, spread) {
    const arr = points.map((p) => ({ id: p.id, x: p.x, y: p.y, z: p.z }));
    if (spread && arr.length > 1) {
      const minDist = 0.14;
      for (let iter = 0; iter < 10; iter++) {
        for (let i = 0; i < arr.length; i++) {
          for (let j = i + 1; j < arr.length; j++) {
            let dx = arr[j].x - arr[i].x;
            let dy = arr[j].y - arr[i].y;
            let dz = arr[j].z - arr[i].z;
            let d = Math.hypot(dx, dy, dz);
            if (d < minDist) {
              if (d < 1e-4) {
                dx = 0.01;
                dy = 0.01;
                dz = 0.01;
                d = 0.0173;
              }
              const push = (minDist - d) * 0.5;
              const ux = (dx / d) * push,
                uy = (dy / d) * push,
                uz = (dz / d) * push;
              arr[i].x -= ux;
              arr[i].y -= uy;
              arr[i].z -= uz;
              arr[j].x += ux;
              arr[j].y += uy;
              arr[j].z += uz;
            }
          }
        }
      }
    }
    const pos = new Map();
    for (const p of arr) pos.set(p.id, { x: p.x, y: p.y, z: p.z });
    return pos;
  }

  // Below this plot width the pole words leave the ticks and the corners (see poleLabels).
  const COMPACT_WIDTH = 520;

  function axis2D(meta, compact) {
    return {
      title: compact
        ? { text: "" }
        : {
            text: meta.title,
            font: { size: 12, color: "#cbd5e1" },
            standoff: 10,
          },
      range: compact ? [-2.35, 2.35] : [-2.6, 2.6],
      tickvals: [-2, -1, 0, 1, 2],
      ticktext: compact
        ? ["−2", "−1", "0", "+1", "+2"]
        : [`−2 ${meta.low}`, "−1", "0", "+1", `+2 ${meta.high}`],
      tickfont: { size: compact ? 10 : 11, color: "#94a3b8" },
      gridcolor: "rgba(51, 65, 85, 0.42)",
      gridwidth: 1,
      zeroline: true,
      zerolinecolor: "rgba(148, 163, 184, 0.55)",
      zerolinewidth: 1.5,
      fixedrange: true,
    };
  }

  function axis3D(meta) {
    return {
      title: { text: meta.title, font: { size: 11, color: "#cbd5e1" } },
      range: [-2.35, 2.35],
      tickvals: [-2, -1, 0, 1, 2],
      ticktext: [`−2 ${meta.low}`, "−1", "0", "+1", `+2 ${meta.high}`],
      tickfont: { size: 10, color: "#94a3b8" },
      gridcolor: "rgba(51, 65, 85, 0.5)",
      zerolinecolor: "rgba(148, 163, 184, 0.45)",
      zerolinewidth: 2,
      showbackground: true,
      backgroundcolor: "rgba(11, 18, 32, 0.52)",
      showspikes: false,
    };
  }

  // Crisp 3D coordinate crosshairs through (0,0,0) — far clearer than opaque intersecting planes.
  function zeroCrosshairs3D() {
    const lo = -2.35,
      hi = 2.35;
    const line = (x, y, z) => ({
      type: "scatter3d",
      mode: "lines",
      x,
      y,
      z,
      line: { color: "rgba(148, 163, 184, 0.45)", width: 2.5 },
      hoverinfo: "skip",
      showlegend: false,
    });
    return [
      line([lo, hi], [0, 0], [0, 0]),
      line([0, 0], [lo, hi], [0, 0]),
      line([0, 0], [0, 0], [lo, hi]),
    ];
  }

  // Narrow plots: the pole words sit outside the plot, along each axis, pointing outwards.
  function poleLabels(cfg, strip) {
    const font = { size: 10.5, color: "#a8b3c7" };
    const x = cfg.xAxis;
    const out = [
      { x: 0, xanchor: "left", text: `← ${x.low}` },
      { x: 1, xanchor: "right", text: `${x.high} →` },
    ].map((a) => ({
      ...a,
      xref: "paper",
      yref: "paper",
      y: 0,
      yanchor: "top",
      yshift: -20,
      showarrow: false,
      font,
    }));
    out.push({
      x: 0.5,
      xref: "paper",
      yref: "paper",
      y: 0,
      yanchor: "top",
      yshift: -36,
      showarrow: false,
      text: x.title,
      font: { size: 10.5, color: "rgba(148, 163, 184, 0.7)" },
    });
    if (!strip) {
      const y = cfg.yAxis;
      for (const [pos, text] of [
        [0, `← ${y.low}`],
        [1, `${y.high} →`],
      ]) {
        out.push({
          x: 0,
          xref: "paper",
          yref: "paper",
          y: pos,
          xanchor: "right",
          yanchor: pos ? "top" : "bottom",
          xshift: -22,
          textangle: -90,
          showarrow: false,
          text,
          font,
        });
      }
    }
    return out;
  }

  function render2D(el, points, opts, cfg) {
    const compact = el.clientWidth > 0 && el.clientWidth < COMPACT_WIDTH;
    const strip =
      cfg.strip && stackRows(points, cfg.xKey, el.clientWidth, opts.labels);
    const positions = strip
      ? strip.pos
      : spread2D(points, cfg.xKey, cfg.yKey, opts.jitter);
    const ids = [];
    const xs = [],
      ys = [],
      labels = [],
      textpos = [],
      colors = [],
      sizes = [],
      hover = [],
      lineColors = [],
      lineWidths = [],
      symbols = [];

    for (const p of points) {
      const pt = positions.get(p.id);
      const isSel = opts.selected === p.id;
      ids.push(p.id);
      xs.push(pt.x);
      ys.push(pt.y);
      labels.push(esc(shortName(p.name)));
      textpos.push(pt.textpos);
      colors.push(cfg.color || COLORS[p.conf] || COLORS.ohne);
      sizes.push(isSel ? 14 : 10);
      hover.push(`<b>${esc(p.name)}</b><br>${p.hover}`);
      // An open ring is drawn in the marker colour, with the line width as its stroke.
      symbols.push(p.open ? "circle-open" : "circle");
      lineColors.push(isSel ? "#f8fafc" : "rgba(7, 12, 22, 0.85)");
      lineWidths.push(p.open ? 2 : isSel ? 2.5 : 1.3);
    }

    const data = [];
    if (opts.selected) {
      const sel = points.find((p) => p.id === opts.selected);
      if (sel) {
        const pt = positions.get(sel.id);
        data.push({
          type: "scatter",
          mode: "markers",
          x: [pt.x],
          y: [pt.y],
          hoverinfo: "skip",
          showlegend: false,
          marker: {
            size: 26,
            color: "rgba(227, 179, 65, 0.16)",
            line: { color: "#e3b341", width: 2 },
          },
        });
      }
    }

    data.push({
      type: "scatter",
      mode: opts.labels ? "markers+text" : "markers",
      name: "Gäste",
      x: xs,
      y: ys,
      text: labels,
      textposition: textpos,
      textfont: {
        size: 9.8,
        color: "#cbd5e1",
        family: "ui-sans-serif, system-ui, -apple-system, sans-serif",
      },
      customdata: hover,
      hovertemplate: "%{customdata}<extra></extra>",
      marker: {
        size: sizes,
        color: colors,
        symbol: symbols,
        line: { color: lineColors, width: lineWidths },
      },
      cliponaxis: false,
    });

    const annotations = compact
      ? poleLabels(cfg, strip)
      : cfg.quadrants.map((q) => ({
      x: q.x,
      y: q.y,
      xref: "x",
      yref: "y",
      text: q.text,
      showarrow: false,
      xanchor: q.align,
      yanchor: q.y > 0 ? "top" : "bottom",
      font: { size: 10.5, color: "rgba(148, 163, 184, 0.58)" },
    }));

    if (points.length === 0 && !opts.loading) {
      annotations.push({
        text: "Keine Gäste mit diesen Filtern auf dieser Projektion",
        x: 0.5,
        y: 0.5,
        xref: "paper",
        yref: "paper",
        showarrow: false,
        font: { color: "#94a3b8", size: 14 },
      });
    }

    const lay = {
      paper_bgcolor: "rgba(0,0,0,0)",
      plot_bgcolor: "rgba(9, 15, 27, 0.55)",
      margin: { l: 56, r: 24, t: 18, b: 48 },
      showlegend: false,
      // The axes are fixed, so a drag has nothing to do: let it scroll the page on touchscreens.
      dragmode: false,
      hovermode: "closest",
      hoverlabel: {
        bgcolor: "#0b1220",
        bordercolor: "#334155",
        font: { color: "#e2e8f0", size: 12 },
      },
      xaxis: axis2D(cfg.xAxis, compact),
      yaxis: strip
        ? {
            visible: false,
            fixedrange: true,
            range: [-strip.reach, strip.reach],
          }
        : { ...axis2D(cfg.yAxis, compact), automargin: !compact },
      annotations,
    };
    if (strip) {
      lay.xaxis.range = stripRange(el.clientWidth);
      lay.margin.l = 24;
    }
    if (compact) {
      lay.margin = { l: strip ? 8 : 40, r: 8, t: 6, b: 54 };
    }

    const config = {
      responsive: true,
      displaylogo: false,
      displayModeBar: false,
    };

    el.__rzIds = ids;
    const modeChanged = el.__rzMode !== opts.mode;
    el.__rzMode = opts.mode;

    if (!el.__rzInitialized || modeChanged) {
      Plotly.newPlot(el, data, lay, config);
      bindEvents(el);
    } else {
      Plotly.react(el, data, lay, config);
    }
  }

  function render3D(el, points, opts) {
    const positions = spread3D(points, opts.jitter);
    const ids = [];
    const xs = [],
      ys = [],
      zs = [],
      labels = [],
      colors = [],
      sizes = [],
      hover = [],
      lineColors = [];

    for (const p of points) {
      const pt = positions.get(p.id);
      const isSel = opts.selected === p.id;
      ids.push(p.id);
      xs.push(pt.x);
      ys.push(pt.y);
      zs.push(pt.z);
      labels.push(esc(shortName(p.name)));
      colors.push(COLORS[p.conf] || COLORS.ohne);
      sizes.push(isSel ? 11 : 8);
      hover.push(`<b>${esc(p.name)}</b><br>${p.hover}`);
      lineColors.push(isSel ? "#f8fafc" : "rgba(5, 10, 20, 0.7)");
    }

    const data = zeroCrosshairs3D();
    data.push({
      type: "scatter3d",
      mode: opts.labels ? "markers+text" : "markers",
      name: "Gäste",
      x: xs,
      y: ys,
      z: zs,
      text: labels,
      textposition: "top center",
      textfont: { size: 10, color: "#cbd5e1" },
      customdata: hover,
      hovertemplate: "%{customdata}<extra></extra>",
      marker: {
        size: sizes,
        color: colors,
        line: { color: lineColors, width: 1.5 },
      },
    });

    if (opts.selected) {
      const sel = points.find((p) => p.id === opts.selected);
      if (sel) {
        const pt = positions.get(sel.id);
        data.push({
          type: "scatter3d",
          mode: "markers",
          hoverinfo: "skip",
          x: [pt.x],
          y: [pt.y],
          z: [pt.z],
          marker: {
            size: 18,
            color: "rgba(227, 179, 65, 0.14)",
            symbol: "circle",
            line: { color: "#e3b341", width: 3 },
          },
          showlegend: false,
        });
      }
    }

    const eye = opts.camera
      ? { x: opts.camera[0], y: opts.camera[1], z: opts.camera[2] }
      : { x: 1.6, y: 1.5, z: 1.05 };
    const camera = el.__rzCamera || {
      eye,
      up: { x: 0, y: 0, z: 1 },
      center: { x: 0, y: 0, z: 0 },
    };

    const lay = {
      paper_bgcolor: "rgba(0,0,0,0)",
      margin: { l: 0, r: 0, t: 6, b: 0 },
      showlegend: false,
      hoverlabel: {
        bgcolor: "#0b1220",
        bordercolor: "#334155",
        font: { color: "#e2e8f0", size: 12 },
      },
      scene: {
        xaxis: axis3D(AXIS_META.lr),
        yaxis: axis3D(AXIS_META.la),
        zaxis: axis3D(AXIS_META.ki),
        camera,
        aspectmode: "cube",
        dragmode: "orbit",
        bgcolor: "rgba(0,0,0,0)",
      },
    };

    if (points.length === 0 && !opts.loading) {
      lay.annotations = [
        {
          text: "Keine Gäste mit allen drei Kernachsen in dieser Auswahl",
          x: 0.5,
          y: 0.5,
          xref: "paper",
          yref: "paper",
          showarrow: false,
          font: { color: "#94a3b8", size: 14 },
        },
      ];
    }

    const config = {
      responsive: true,
      displaylogo: false,
      modeBarButtonsToRemove: ["sendDataToCloud", "hoverClosest3d"],
    };

    el.__rzIds = ids;
    const modeChanged = el.__rzMode !== opts.mode;
    el.__rzMode = opts.mode;

    if (!el.__rzInitialized || modeChanged) {
      el.__rzCamera = camera;
      Plotly.newPlot(el, data, lay, config);
      bindEvents(el);
    } else {
      Plotly.react(el, data, lay, config);
    }
  }

  function bindEvents(el) {
    el.__rzInitialized = true;
    el.removeAllListeners && el.removeAllListeners("plotly_click");
    el.removeAllListeners && el.removeAllListeners("plotly_relayout");
    el.removeAllListeners && el.removeAllListeners("plotly_hover");
    el.removeAllListeners && el.removeAllListeners("plotly_unhover");
    el.on("plotly_relayout", (ev) => {
      const cam = ev && ev["scene.camera"];
      if (!cam) return;
      el.__rzCamera = cam;
      // The address keeps the angle, so a copied link shows the same view.
      if (window.rzOnCamera && cam.eye) window.rzOnCamera(cam.eye.x, cam.eye.y, cam.eye.z);
    });
    // Plotly's 3D scenes emit plotly_click on every redraw while a button is down over a point, also
    // during a drag. Selecting right there redraws, which emits the next click: an endless loop that
    // freezes the page. So events only note the point under the pointer, and bindPointer() selects it
    // on release. 2D plots emit plotly_click once, after the release.
    if (el.__rzMode !== "3d") {
      el.on("plotly_click", (ev) => select(guestAt(el, ev)));
      return;
    }
    el.__rzHover = null;
    const note = (ev) => (el.__rzHover = guestAt(el, ev));
    el.on("plotly_hover", note);
    el.on("plotly_click", note);
    el.on("plotly_unhover", () => (el.__rzHover = null));
    bindPointer(el);
  }

  function guestAt(el, ev) {
    const pt = ev && ev.points && ev.points[0];
    if (!pt || !pt.data || pt.data.name !== "Gäste") return null;
    return (el.__rzIds || [])[pt.pointNumber] || null;
  }

  function select(id) {
    if (id && window.rzOnSelect) window.rzOnSelect(id);
  }

  // A press and release in the same place selects the point there; anything else was a rotation.
  function bindPointer(el) {
    if (el.__rzPointer) return;
    el.__rzPointer = true;
    let down = null;
    el.addEventListener(
      "pointerdown",
      (ev) => {
        down =
          ev.isPrimary && ev.button === 0 ? [ev.clientX, ev.clientY] : null;
      },
      true,
    );
    el.addEventListener(
      "pointerup",
      (ev) => {
        const from = down;
        down = null;
        if (!from || el.__rzMode !== "3d") return;
        if (Math.hypot(ev.clientX - from[0], ev.clientY - from[1]) > 4) return;
        // Plotly finds the point under the pointer a few frames later, which matters on touchscreens.
        setTimeout(() => {
          if (el.__rzMode === "3d") select(el.__rzHover);
        }, 80);
      },
      true,
    );
  }

  // Frees a plot that leaves the page and stops its draw loop.
  window.rzCloudPurge = function (el) {
    if (!el || !window.Plotly || !el.__rzInitialized) return;
    el.__rzInitialized = false;
    el.__rzMode = null;
    Plotly.purge(el);
  };

  // Plotly loads in the background; until then only the latest plot is remembered.
  let waiting = null;
  window.rzCloudReady = function () {
    const args = waiting;
    waiting = null;
    if (args && args[0].isConnected) window.rzCloudRender(...args);
  };

  window.rzCloudRender = function (el, pointsJson, optsJson) {
    if (!el) return;
    if (!window.Plotly) {
      waiting = [el, pointsJson, optsJson];
      return;
    }
    const points = JSON.parse(pointsJson);
    const opts = JSON.parse(optsJson);
    const mode = opts.mode || "lr_la";
    el.__rzLast = [pointsJson, optsJson];
    el.__rzCompact = el.clientWidth > 0 && el.clientWidth < COMPACT_WIDTH;
    if (!el.__rzResize && window.ResizeObserver) {
      // Turning a phone can cross COMPACT_WIDTH: then the axes need a new layout, not just a resize.
      el.__rzResize = new ResizeObserver(() => {
        const compact = el.clientWidth > 0 && el.clientWidth < COMPACT_WIDTH;
        if (compact !== el.__rzCompact && el.__rzInitialized && el.__rzLast)
          window.rzCloudRender(el, ...el.__rzLast);
      });
      el.__rzResize.observe(el);
    }
    if (mode === "3d") {
      render3D(el, points, opts);
    } else {
      render2D(el, points, opts, modeConfig(mode));
    }
  };
})();
