import { api } from "./tauri-api.js";
import { h, plural, emptyState } from "./ui.js";
import { icon } from "./icons.js";
import { pageHead, cardHead } from "./components.js";
import { barChart, lineChart, donut } from "./charts.js";
import { fromISO, formatDate, formatDateShort, MONTHS_LONG, WEEKDAYS_SHORT } from "./dates.js";
import { priorityLabel } from "./badges.js";
import { PRIORITY_COLORS } from "./dashboard.js";
import { navigate } from "./navigation.js";

const pct = (n) => `${Math.round(n)}%`;

function kpi(label, value, foot, ic, tone = "") {
  return h("div", { class: `card stat ${tone}` }, h("div", { class: "label" }, icon(ic, 15), label), h("div", { class: "value" }, value), h("div", { class: "foot" }, foot));
}

function hbar(label, value, total, color, right) {
  const w = total > 0 ? (value / total) * 100 : 0;
  return h("div", { class: "hbar" }, h("div", { class: "lab", style: { "--c": color } }, h("i"), h("span", null, label)), h("div", { class: "bar thick", style: { "--c": color } }, h("i", { style: { width: `${w}%` } })), h("div", { class: "val" }, right));
}

export async function render(container) {
  const a = await api.getAnalytics();
  const t = a.totals;
  const tr = a.trends;
  if (t.total === 0) {
    container.append(pageHead({ title: "Analytics", subtitle: "Completion statistics and productivity trends." }), h("div", { class: "card" }, emptyState({ iconName: "analytics", title: "Nothing to analyse yet", text: "Create and complete a few tasks and your trends will show up here." })));
    return;
  }
  const change = tr.change_pct;
  container.append(
    pageHead({ title: "Analytics", subtitle: "Completion statistics and productivity trends, calculated from your tasks." }),
    h("div", { class: "insight-grid" },
      kpi("Completion rate", pct(t.completion_rate), `${t.completed} of ${t.total - t.cancelled} tasks`, "target", "good"),
      kpi("Completed, last 30 days", String(tr.completed_last_30), change == null ? "No earlier period to compare" : h("span", { class: change >= 0 ? "delta-up" : "delta-down" }, `${change >= 0 ? "▲" : "▼"} ${Math.abs(Math.round(change))}% vs previous 30 days`), "check"),
      kpi("Current streak", plural(tr.streak_days, "day"), tr.best_day ? `Best day: ${tr.best_day.count} on ${formatDateShort(tr.best_day.date)}` : "Complete a task to start one", "flame"),
      kpi("Finished on time", tr.on_time_rate == null ? "–" : pct(tr.on_time_rate), `${tr.average_per_day.toFixed(1)} tasks per day on average`, "clock")));

  const daily = a.daily;
  container.append(h("div", { class: "card", style: { marginBottom: "16px" } },
    cardHead("Daily completions", h("div", { class: "legend" }, h("span", null, h("i", { style: { background: "var(--accent)" } }), "Completed"), h("span", null, h("i", { style: { background: "var(--accent-2)" } }), "Created"), h("span", { class: "hint" }, "Last 30 days"))),
    lineChart({ width: 1100, height: 230, labels: daily.map((d) => `${fromISO(d.start).getDate()}`), labelEvery: 3, tipTitles: daily.map((d) => `${WEEKDAYS_SHORT[fromISO(d.start).getDay()]}, ${formatDateShort(d.start)}`),
      series: [{ name: "Completed", color: "var(--accent)", values: daily.map((d) => d.completed) }, { name: "Created", color: "var(--accent-2)", opacity: 0.7, dashed: true, values: daily.map((d) => d.created) }] })));

  const weekly = a.weekly;
  const monthly = a.monthly;
  container.append(h("div", { class: "grid cols-2", style: { marginBottom: "16px" } },
    h("div", { class: "card" }, cardHead("Weekly completions", h("span", { class: "hint" }, "Last 12 weeks, Monday start")),
      barChart({ labels: weekly.map((w) => formatDateShort(w.start).replace(/ \d{4}$/, "")), labelEvery: 2, tipTitles: weekly.map((w) => `Week of ${formatDate(w.start)}`), series: [{ name: "Completed", color: "var(--accent)", values: weekly.map((w) => w.completed) }, { name: "Created", color: "var(--accent-2)", opacity: 0.5, values: weekly.map((w) => w.created) }] })),
    h("div", { class: "card" }, cardHead("Monthly completions", h("span", { class: "hint" }, "Last 12 months")),
      barChart({ labels: monthly.map((m) => MONTHS_LONG[fromISO(m.start).getMonth()].slice(0, 3)), tipTitles: monthly.map((m) => `${MONTHS_LONG[fromISO(m.start).getMonth()]} ${fromISO(m.start).getFullYear()}`), series: [{ name: "Completed", color: "var(--accent)", values: monthly.map((m) => m.completed) }, { name: "Created", color: "var(--accent-2)", opacity: 0.5, values: monthly.map((m) => m.created) }] }))));

  const pri = a.priority;
  const ov = a.overdue;
  container.append(h("div", { class: "grid cols-2", style: { marginBottom: "16px" } },
    h("div", { class: "card" }, cardHead("Priority distribution", h("span", { class: "hint" }, "Excludes cancelled")),
      h("div", { class: "donut-row", style: { marginBottom: "10px" } },
        donut({ size: 128, thickness: 15, center: { value: pri.reduce((s, p) => s + p.total, 0), label: "tasks" }, segments: pri.map((p) => ({ label: priorityLabel(p.priority), value: p.total, color: PRIORITY_COLORS[p.priority] })) }),
        h("div", { style: { flex: 1 } }, pri.map((p) => hbar(priorityLabel(p.priority), p.completed, p.total, PRIORITY_COLORS[p.priority], `${p.completed}/${p.total} · ${pct(p.completion_rate)}`))))),
    h("div", { class: "card" }, cardHead("Overdue tasks", h("a", { class: "card-link", href: "#/tasks", onclick: () => navigate("tasks") }, "Review")),
      ov.count === 0 ? emptyState({ compact: true, iconName: "check", title: "Nothing overdue", text: "Every open task is on schedule." })
        : h("div", null,
          h("div", { class: "kpi-split", style: { marginBottom: "12px" } }, h("div", null, h("b", { style: { color: "var(--danger)" } }, ov.count), h("span", null, "overdue")), h("div", null, h("b", null, plural(ov.oldest_days, "day")), h("span", null, "oldest")), h("div", null, h("b", null, ov.average_days.toFixed(1)), h("span", null, "avg days late"))),
          ov.by_priority.filter(([, n]) => n > 0).map(([p, n]) => hbar(priorityLabel(p), n, ov.count, PRIORITY_COLORS[p], String(n))),
          h("div", { class: "faint", style: { fontSize: "12px", margin: "12px 0 2px" } }, "By project"),
          ov.by_project.slice(0, 4).map((p) => hbar(p.name, p.count, ov.count, p.color || "var(--text-3)", String(p.count)))))));

  container.append(h("div", { class: "card" }, cardHead("Project progress"),
    a.projects.length ? h("div", null, a.projects.map((p) => hbar(p.project ? p.project.name : p.name, p.completed, Math.max(p.total - p.cancelled, 1), p.color, `${p.completed}/${p.total - p.cancelled} · ${pct(p.progress)}`)).map((row, i) => { row.style.gridTemplateColumns = "180px minmax(0,1fr) 120px"; return row; }))
      : emptyState({ compact: true, iconName: "projects", title: "No projects", text: "Create a project to track progress here." })));
}

export const route = { id: "analytics", title: "Analytics", render };
