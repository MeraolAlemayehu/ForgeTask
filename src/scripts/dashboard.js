import { api } from "./tauri-api.js";
import { h, clear, emptyState, plural } from "./ui.js";
import { icon } from "./icons.js";
import { store } from "./state.js";
import { taskRow, cardHead } from "./components.js";
import { barChart, lineChart, donut, progressRing } from "./charts.js";
import { greeting, formatLongDate, WEEKDAYS_SHORT, MONTHS_LONG, fromISO, formatDateShort, timeAgo } from "./dates.js";
import { openTaskForm } from "./task-form.js";
import { navigate } from "./navigation.js";
import { priorityLabel } from "./badges.js";

const ACTIVITY = {
  created: ["plus", "var(--accent)"], completed: ["check", "var(--success)"], reopened: ["arrowUp", "var(--warning)"],
  deleted: ["trash", "var(--danger)"], updated: ["edit", "var(--accent-2)"], moved: ["kanban", "var(--accent-2)"],
  cancelled: ["x", "var(--text-3)"], imported: ["download", "var(--accent)"],
};

export const PRIORITY_COLORS = { low: "var(--p-low)", medium: "var(--p-medium)", high: "var(--p-high)", critical: "var(--p-critical)" };

function projectProgress(projects) {
  if (!projects.length) return emptyState({ compact: true, iconName: "projects", title: "No active projects", text: "Group related tasks and track how far along they are.", actionLabel: "New project", onAction: () => navigate("projects") });
  return h("div", null, projects.map((p) =>
    h("div", { class: "proj-row", onclick: () => navigate(`projects/${p.id}`) },
      h("div", { class: "name" }, h("i", { style: { background: p.color } }), h("span", null, p.name)),
      h("div", { class: "pct" }, `${Math.round(p.progress)}%`),
      h("div", { class: "bar", title: `${p.completed} of ${p.total - p.cancelled} done` }, h("i", { style: { width: `${p.progress}%`, "--c": p.color } })))));
}

export async function render(container) {
  const d = await api.getDashboard();
  const t = d.totals;
  const name = (store.settings.display_name || "").trim();
  const left = d.today_priorities.length;
  const summary = t.total === 0
    ? "Your workspace is empty. Create your first task to get started."
    : t.overdue > 0
      ? `${plural(t.overdue, "task")} overdue. ${left ? `${plural(left, "task")} need attention today.` : ""}`
      : left ? `${plural(left, "task")} on your plate today.` : "Nothing due today. A good moment to plan ahead.";

  container.append(
    h("div", { class: "card hero" },
      h("div", null,
        h("div", { class: "date" }, formatLongDate(new Date())),
        h("h1", null, `${greeting()}${name ? `, ${name}` : ""}`),
        h("p", null, summary),
        h("div", { class: "hero-actions" },
          h("button", { class: "btn btn-primary", type: "button", onclick: () => openTaskForm() }, icon("plus", 16), "New task"),
          h("button", { class: "btn", type: "button", onclick: () => navigate("today") }, "Open Today"))),
      progressRing({ value: t.completion_rate, size: 150, label: "completed" })),

    h("div", { class: "grid cols-4", style: { marginBottom: "16px" } },
      stat("Total tasks", t.total, "tasks", `${t.cancelled} cancelled`),
      stat("Completed", t.completed, "check", `${Math.round(t.completion_rate)}% completion rate`, "good"),
      stat("Pending", t.pending, "clock", "backlog, to do and in progress"),
      stat("Overdue", t.overdue, "alert", t.overdue ? "past their due date" : "all on schedule", t.overdue ? "danger" : "")),
  );

  // Weekly + priority
  const week = d.weekly;
  const weekLabels = week.map((p) => WEEKDAYS_SHORT[fromISO(p.start).getDay()]);
  const openByPriority = d.priority.map((p) => ({ label: priorityLabel(p.priority), value: p.pending, color: PRIORITY_COLORS[p.priority] }));
  const openTotal = openByPriority.reduce((a, b) => a + b.value, 0);

  container.append(h("div", { class: "grid main-side", style: { marginBottom: "16px" } },
    h("div", { class: "card" },
      cardHead("This week", h("div", { class: "legend" }, h("span", null, h("i", { style: { background: "var(--accent)" } }), "Completed"), h("span", null, h("i", { style: { background: "var(--accent-2)", opacity: 0.5 } }), "Created"))),
      barChart({
        labels: weekLabels, tipTitles: week.map((p) => formatDateShort(p.start)),
        series: [{ name: "Completed", color: "var(--accent)", values: week.map((p) => p.completed) }, { name: "Created", color: "var(--accent-2)", opacity: 0.5, values: week.map((p) => p.created) }],
      })),
    h("div", { class: "card" },
      cardHead("Open by priority"),
      openTotal === 0
        ? emptyState({ compact: true, iconName: "flag", title: "No open tasks", text: "Everything is done or nothing has been added yet." })
        : h("div", { class: "donut-row" },
          donut({ segments: openByPriority, size: 140, thickness: 16, center: { value: openTotal, label: "open" } }),
          h("ul", { class: "donut-legend" }, openByPriority.map((s) => h("li", null, h("i", { style: { background: s.color } }), s.label, h("b", null, s.value))))))));

  // Monthly + projects
  const months = d.monthly;
  container.append(h("div", { class: "grid cols-2", style: { marginBottom: "16px" } },
    h("div", { class: "card" },
      cardHead("Monthly trend", h("span", { class: "hint" }, "Last 6 months")),
      lineChart({
        labels: months.map((p) => MONTHS_LONG[fromISO(p.start).getMonth()].slice(0, 3)),
        tipTitles: months.map((p) => `${MONTHS_LONG[fromISO(p.start).getMonth()]} ${fromISO(p.start).getFullYear()}`),
        series: [{ name: "Completed", color: "var(--accent)", values: months.map((p) => p.completed) }, { name: "Created", color: "var(--accent-2)", opacity: 0.6, dashed: true, values: months.map((p) => p.created) }],
      })),
    h("div", { class: "card" }, cardHead("Project progress", h("a", { class: "card-link", href: "#/projects" }, "All projects")), projectProgress(d.projects))));

  // Lists
  const list = (tasks, empty) => tasks.length ? h("div", { class: "mini-list task-list" }, tasks.map((x) => taskRow(x, { compact: true }))) : emptyState({ compact: true, ...empty });
  const act = d.recent_activity;
  container.append(h("div", { class: "grid cols-3" },
    h("div", { class: "card" }, cardHead("Today’s priorities", h("a", { class: "card-link", href: "#/today" }, "View all")), list(d.today_priorities, { iconName: "target", title: "Clear for today", text: "No tasks due today or overdue." })),
    h("div", { class: "card" }, cardHead("Upcoming deadlines", h("a", { class: "card-link", href: "#/upcoming" }, "View all")), list(d.upcoming, { iconName: "upcoming", title: "No deadlines ahead", text: "Nothing due in the next two weeks." })),
    h("div", { class: "card" }, cardHead("Recent activity"),
      act.length
        ? h("ul", { class: "activity" }, act.map((a) => {
          const [ic, color] = ACTIVITY[a.action] || ["info", "var(--accent)"];
          return h("li", null, h("span", { class: "ico", style: { "--c": color } }, icon(ic, 13)), h("span", { class: "msg", title: a.message }, a.message), h("time", null, timeAgo(a.created_at)));
        }))
        : emptyState({ compact: true, iconName: "clock", title: "No activity yet", text: "Changes you make show up here." }))));
}

function stat(label, value, ic, foot, tone = "") {
  return h("div", { class: `card stat ${tone}` }, h("div", { class: "label" }, icon(ic === "tasks" ? "tasks" : ic, 15), label), h("div", { class: "value" }, String(value)), h("div", { class: "foot" }, foot));
}

export const route = { id: "dashboard", title: "Dashboard", render };
