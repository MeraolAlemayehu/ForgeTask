import { api } from "./tauri-api.js";
import { h, clear, emptyState, errorBox } from "./ui.js";
import { icon } from "./icons.js";
import { store } from "./state.js";
import { taskList } from "./components.js";
import { openTaskForm, openTaskDetail } from "./task-form.js";
import { toISO, fromISO, addDays, startOfWeek, todayISO, MONTHS_LONG, WEEKDAYS_SHORT, formatLongDate } from "./dates.js";

// View state survives navigation within a session.
let mode = "month";
let cursor = new Date();
let selected = todayISO();

export async function render(container) {
  const weekStart = () => store.settings.week_start || "monday";
  const body = h("div");

  const range = () => {
    if (mode === "week") {
      const start = startOfWeek(cursor, weekStart());
      return { start, days: 7 };
    }
    const first = new Date(cursor.getFullYear(), cursor.getMonth(), 1);
    return { start: startOfWeek(first, weekStart()), days: 42 };
  };

  async function draw() {
    const { start, days } = range();
    const from = toISO(start);
    const to = toISO(addDays(start, days - 1));
    let tasks;
    try {
      tasks = await api.listTasks({ due_from: from, due_to: to, sort_by: "priority", descending: true });
    } catch (e) {
      clear(body).append(errorBox(e));
      return;
    }
    tasks = tasks.filter((t) => t.status !== "cancelled");
    const byDay = new Map();
    tasks.forEach((t) => byDay.set(t.due_date, [...(byDay.get(t.due_date) || []), t]));

    const title = mode === "month"
      ? `${MONTHS_LONG[cursor.getMonth()]} ${cursor.getFullYear()}`
      : (() => { const end = addDays(start, 6); return `${MONTHS_LONG[start.getMonth()].slice(0, 3)} ${start.getDate()} – ${start.getMonth() === end.getMonth() ? "" : `${MONTHS_LONG[end.getMonth()].slice(0, 3)} `}${end.getDate()}, ${end.getFullYear()}`; })();
    const step = (dir) => {
      cursor = mode === "month" ? new Date(cursor.getFullYear(), cursor.getMonth() + dir, 1) : addDays(cursor, 7 * dir);
      draw();
    };
    const head = h("div", { class: "cal-head" },
      h("h2", null, title),
      h("button", { class: "btn btn-icon", type: "button", "aria-label": "Previous", onclick: () => step(-1), style: { border: "1px solid var(--border-strong)" } }, icon("chevL", 16)),
      h("button", { class: "btn btn-icon", type: "button", "aria-label": "Next", onclick: () => step(1), style: { border: "1px solid var(--border-strong)" } }, icon("chevR", 16)),
      h("button", { class: "btn btn-sm", type: "button", onclick: () => { cursor = new Date(); selected = todayISO(); draw(); } }, "Today"),
      h("span", { class: "spacer" }),
      h("div", { class: "segmented" }, ["month", "week"].map((m) => h("button", { type: "button", class: mode === m ? "active" : "", onclick: () => { mode = m; draw(); } }, m === "month" ? "Month" : "Week"))),
      h("button", { class: "btn btn-primary", type: "button", onclick: () => openTaskForm({ defaults: { due_date: selected } }) }, icon("plus", 16), "New task"));

    const dow = Array.from({ length: 7 }, (_, i) => WEEKDAYS_SHORT[(start.getDay() + i) % 7]);
    const today = todayISO();
    const grid = h("div", { class: "cal-grid" });
    for (let i = 0; i < days; i++) {
      const d = addDays(start, i);
      const iso = toISO(d);
      const list = byDay.get(iso) || [];
      const limit = mode === "week" ? 99 : 3;
      const cell = h("div", {
        class: `cal-day ${iso === today ? "today" : ""} ${iso === selected ? "selected" : ""} ${mode === "month" && d.getMonth() !== cursor.getMonth() ? "other" : ""}`,
        role: "button", tabindex: 0, "aria-label": `${formatLongDate(d)}, ${list.length} tasks`,
        onclick: () => { selected = iso; draw(); },
        ondblclick: () => openTaskForm({ defaults: { due_date: iso } }),
        onkeydown: (e) => { if (e.key === "Enter") { selected = iso; draw(); } },
      },
      h("div", { class: "top" }, h("span", { class: "num-d" }, d.getDate()),
        h("button", { class: "add", type: "button", title: "Add task on this day", "aria-label": `Add task on ${iso}`, onclick: (e) => { e.stopPropagation(); openTaskForm({ defaults: { due_date: iso } }); } }, icon("plus", 14))),
      list.slice(0, limit).map((t) => h("div", { class: `cal-pill ${t.status === "completed" ? "done" : ""}`, style: { "--c": `var(--p-${t.priority})` }, title: t.title, onclick: (e) => { e.stopPropagation(); openTaskDetail(t); } }, h("span", null, t.title))),
      list.length > limit ? h("div", { class: "cal-more" }, `+${list.length - limit} more`) : null);
      grid.append(cell);
    }

    const selList = byDay.get(selected) || [];
    const inRange = selected >= from && selected <= to;
    const panel = h("div", { class: "card day-panel" },
      h("div", { class: "card-head" }, h("h2", null, formatLongDate(fromISO(selected))), h("button", { class: "btn btn-sm", type: "button", onclick: () => openTaskForm({ defaults: { due_date: selected } }) }, icon("plus", 14), "Add task")),
      !inRange ? h("p", { class: "muted" }, "Select a day in this view to see its tasks.")
        : selList.length ? taskList(selList) : emptyState({ compact: true, iconName: "calendar", title: "Nothing scheduled", text: "Double-click a day or use the + button to add a task." }));

    clear(body).append(head, h("div", { class: `cal ${mode}` }, h("div", { class: "cal-dow" }, dow.map((d) => h("div", null, d))), grid), panel);
  }

  container.append(body);
  await draw();
}

export const route = { id: "calendar", title: "Calendar", render, full: false };
