// Lightweight SVG charts: no dependencies, themed through CSS variables.
import { h, s, showTip, hideTip } from "./ui.js";

let uid = 0;
const nextId = (p) => `${p}-${++uid}`;

/** Axis maximum divisible by 4, so all four gridline labels are whole numbers. */
function niceMax(v) {
  const raw = Math.max(v, 4) / 4;
  const pow = 10 ** Math.floor(Math.log10(raw));
  const step = [1, 2, 3, 4, 5, 6, 8, 10].map((m) => m * pow).find((x) => x >= raw - 1e-9);
  return step * 4;
}

function tipHTML(title, rows) {
  return h(
    "div",
    null,
    h("b", null, title),
    rows.map((r) => h("div", { class: "row" }, h("i", { style: { background: r.color } }), `${r.name}: `, h("b", { style: { color: "var(--text)" } }, String(r.value)))),
  );
}

/** Grouped bar chart. `series[i].values` align with `labels`. */
export function barChart({ labels, tipTitles, series, height = 210, width = 640, labelEvery = 1, maxBarWidth = 30 }) {
  const m = { l: 30, r: 6, t: 10, b: 26 };
  const plotW = width - m.l - m.r;
  const plotH = height - m.t - m.b;
  const peak = Math.max(1, ...series.flatMap((x) => x.values));
  const yMax = niceMax(peak);
  const n = labels.length;
  const group = plotW / n;
  const bw = Math.min(maxBarWidth, (group * 0.66) / series.length);
  const svg = s("svg", { class: "chart", viewBox: `0 0 ${width} ${height}`, role: "img" });

  const ticks = 4;
  for (let i = 0; i <= ticks; i++) {
    const y = m.t + plotH - (plotH * i) / ticks;
    svg.append(s("line", { class: "grid-line", x1: m.l, x2: width - m.r, y1: y, y2: y }));
    svg.append(s("text", { x: m.l - 8, y: y + 4, "text-anchor": "end" }, String(Math.round((yMax * i) / ticks))));
  }
  labels.forEach((label, i) => {
    const gx = m.l + group * i + group / 2;
    series.forEach((ser, j) => {
      const v = ser.values[i];
      const bh = (v / yMax) * plotH;
      const x = gx - (bw * series.length) / 2 + bw * j + (j ? 1 : 0);
      if (v > 0) {
        svg.append(s("rect", { class: "bar-rect", x, y: m.t + plotH - bh, width: bw - (series.length > 1 ? 2 : 0), height: Math.max(bh, 2), rx: Math.min(5, bw / 2), fill: ser.color, opacity: ser.opacity ?? 1 }));
      } else {
        svg.append(s("rect", { x, y: m.t + plotH - 2, width: bw - (series.length > 1 ? 2 : 0), height: 2, rx: 1, fill: "var(--border-strong)" }));
      }
    });
    if (i % labelEvery === 0) svg.append(s("text", { x: gx, y: height - 7, "text-anchor": "middle" }, label));
    svg.append(
      s("rect", {
        x: m.l + group * i, y: m.t, width: group, height: plotH, fill: "transparent",
        onmousemove: (e) => showTip(e, tipHTML(tipTitles ? tipTitles[i] : label, series.map((x) => ({ name: x.name, color: x.color, value: x.values[i] })))),
        onmouseleave: hideTip,
      }),
    );
  });
  return svg;
}

/** Monotone cubic (Fritsch–Carlson) path: smooth, but never overshoots the data points. */
function smoothPath(pts) {
  const n = pts.length;
  let d = `M${pts[0][0]},${pts[0][1]}`;
  if (n === 1) return d;
  if (n === 2) return `${d} L${pts[1][0]},${pts[1][1]}`;
  const dx = [], slope = [];
  for (let i = 0; i < n - 1; i++) {
    dx[i] = pts[i + 1][0] - pts[i][0];
    slope[i] = (pts[i + 1][1] - pts[i][1]) / dx[i];
  }
  const t = [slope[0]];
  for (let i = 1; i < n - 1; i++) t[i] = slope[i - 1] * slope[i] <= 0 ? 0 : (slope[i - 1] + slope[i]) / 2;
  t[n - 1] = slope[n - 2];
  for (let i = 0; i < n - 1; i++) {
    if (slope[i] === 0) { t[i] = 0; t[i + 1] = 0; continue; }
    const a = t[i] / slope[i], b = t[i + 1] / slope[i], r = a * a + b * b;
    if (r > 9) { const f = 3 / Math.sqrt(r); t[i] = f * a * slope[i]; t[i + 1] = f * b * slope[i]; }
  }
  for (let i = 0; i < n - 1; i++) {
    const x0 = pts[i][0], y0 = pts[i][1], x1 = pts[i + 1][0], y1 = pts[i + 1][1], h3 = dx[i] / 3;
    d += ` C${x0 + h3},${y0 + t[i] * h3} ${x1 - h3},${y1 - t[i + 1] * h3} ${x1},${y1}`;
  }
  return d;
}

/** Smooth line chart with an optional area fill under the first series. */
export function lineChart({ labels, tipTitles, series, height = 210, width = 640, labelEvery = 1, area = true }) {
  const m = { l: 30, r: 14, t: 12, b: 26 };
  const plotW = width - m.l - m.r;
  const plotH = height - m.t - m.b;
  const peak = Math.max(1, ...series.flatMap((x) => x.values));
  const yMax = niceMax(peak);
  const n = labels.length;
  const x = (i) => m.l + (n === 1 ? plotW / 2 : (plotW * i) / (n - 1));
  const y = (v) => m.t + plotH - (v / yMax) * plotH;
  const svg = s("svg", { class: "chart", viewBox: `0 0 ${width} ${height}`, role: "img" });
  const defs = s("defs");
  svg.append(defs);

  for (let i = 0; i <= 4; i++) {
    const gy = m.t + plotH - (plotH * i) / 4;
    svg.append(s("line", { class: "grid-line", x1: m.l, x2: width - m.r, y1: gy, y2: gy }));
    svg.append(s("text", { x: m.l - 8, y: gy + 4, "text-anchor": "end" }, String(Math.round((yMax * i) / 4))));
  }
  series.forEach((ser, k) => {
    const pts = ser.values.map((v, i) => [x(i), y(v)]);
    const d = smoothPath(pts);
    if (area && k === 0) {
      const gid = nextId("area");
      defs.append(s("linearGradient", { id: gid, x1: 0, y1: 0, x2: 0, y2: 1 }, s("stop", { offset: "0", "stop-color": ser.color, "stop-opacity": "0.28" }), s("stop", { offset: "1", "stop-color": ser.color, "stop-opacity": "0" })));
      svg.append(s("path", { d: `${d} L${pts[pts.length - 1][0]},${m.t + plotH} L${pts[0][0]},${m.t + plotH} Z`, fill: `url(#${gid})` }));
    }
    svg.append(s("path", { class: "line", d, stroke: ser.color, opacity: ser.opacity ?? 1, "stroke-dasharray": ser.dashed ? "4 5" : null }));
  });
  labels.forEach((label, i) => {
    if (i % labelEvery === 0) svg.append(s("text", { x: x(i), y: height - 7, "text-anchor": "middle" }, label));
    const dots = series.map((ser) => s("circle", { class: "dot", cx: x(i), cy: y(ser.values[i]), r: 0, fill: ser.color }));
    dots.forEach((d) => svg.append(d));
    svg.append(
      s("rect", {
        x: x(i) - plotW / n / 2, y: m.t, width: plotW / n, height: plotH, fill: "transparent",
        onmousemove: (e) => {
          dots.forEach((d) => d.setAttribute("r", 4.5));
          showTip(e, tipHTML(tipTitles ? tipTitles[i] : label, series.map((v) => ({ name: v.name, color: v.color, value: v.values[i] }))));
        },
        onmouseleave: () => {
          dots.forEach((d) => d.setAttribute("r", 0));
          hideTip();
        },
      }),
    );
  });
  return svg;
}

/** Donut chart. `segments: [{label, value, color}]`. Center text via `center: {value, label}`. */
export function donut({ segments, size = 150, thickness = 16, center }) {
  const r = (size - thickness) / 2;
  const C = 2 * Math.PI * r;
  const total = segments.reduce((a, b) => a + b.value, 0);
  const svg = s("svg", { viewBox: `0 0 ${size} ${size}`, width: size, height: size, role: "img", style: "flex:none" });
  svg.append(s("circle", { cx: size / 2, cy: size / 2, r, fill: "none", stroke: "var(--elev)", "stroke-width": thickness }));
  let acc = 0;
  if (total > 0) {
    segments.forEach((seg) => {
      if (seg.value <= 0) return;
      const len = (seg.value / total) * C;
      const gap = segments.filter((x) => x.value > 0).length > 1 ? 3 : 0;
      svg.append(
        s("circle", {
          cx: size / 2, cy: size / 2, r, fill: "none", stroke: seg.color, "stroke-width": thickness, "stroke-linecap": "butt",
          "stroke-dasharray": `${Math.max(len - gap, 0.5)} ${C - Math.max(len - gap, 0.5)}`, "stroke-dashoffset": -acc,
          transform: `rotate(-90 ${size / 2} ${size / 2})`,
          onmousemove: (e) => showTip(e, tipHTML(seg.label, [{ name: "Tasks", color: seg.color, value: seg.value }])),
          onmouseleave: hideTip,
        }),
      );
      acc += len;
    });
  }
  if (center) {
    svg.append(s("text", { x: size / 2, y: size / 2 + 4, "text-anchor": "middle", style: "font-size:24px;font-weight:620;fill:var(--text)" }, String(center.value)));
    svg.append(s("text", { x: size / 2, y: size / 2 + 22, "text-anchor": "middle", style: "font-size:11px;fill:var(--text-2)" }, center.label));
  }
  return svg;
}

/** Gradient progress ring with the number inside. */
export function progressRing({ value, size = 150, stroke = 12, label = "complete" }) {
  const pct = Math.max(0, Math.min(100, value));
  const r = (size - stroke) / 2;
  const C = 2 * Math.PI * r;
  const gid = nextId("ring");
  const ring = s("circle", {
    class: "ring-glow", cx: size / 2, cy: size / 2, r, fill: "none", stroke: `url(#${gid})`, "stroke-width": stroke, "stroke-linecap": "round",
    "stroke-dasharray": `${C} ${C}`, "stroke-dashoffset": C, transform: `rotate(-90 ${size / 2} ${size / 2})`,
    style: "transition: stroke-dashoffset 0.9s cubic-bezier(.2,.7,.2,1)",
  });
  requestAnimationFrame(() => requestAnimationFrame(() => ring.setAttribute("stroke-dashoffset", C * (1 - pct / 100))));
  const svg = s(
    "svg", { viewBox: `0 0 ${size} ${size}`, width: size, height: size, role: "img", "aria-label": `${Math.round(pct)}% ${label}` },
    s("defs", null, s("linearGradient", { id: gid, x1: 0, y1: 0, x2: 1, y2: 1 }, s("stop", { offset: "0", "stop-color": "var(--accent)" }), s("stop", { offset: "1", "stop-color": "var(--accent-2)" }))),
    s("circle", { cx: size / 2, cy: size / 2, r, fill: "none", stroke: "var(--elev)", "stroke-width": stroke }),
    ring,
  );
  return h("div", { class: "ring-wrap", style: { width: `${size}px`, height: `${size}px` } }, svg, h("div", { class: "center" }, h("b", null, `${Math.round(pct)}%`), h("span", null, label)));
}
