import { api } from "./tauri-api.js";
import { h, attempt, emptyState, plural } from "./ui.js";
import { icon } from "./icons.js";
import { taskList, taskRow, pageHead, cardHead } from "./components.js";
import { progressRing } from "./charts.js";
import { formatLongDate, todayISO } from "./dates.js";
import { openTaskForm } from "./task-form.js";
import { refreshView, store } from "./state.js";

export async function render(container) {
  const t = await api.getToday();

  const quick = h("input", { class: "input", type: "text", placeholder: "Add a task for today and press Enter…", maxLength: 200, "aria-label": "Quick add task for today" });
  quick.addEventListener("keydown", async (e) => {
    if (e.key !== "Enter" || !quick.value.trim()) return;
    const ok = await attempt(() => api.createTask({ title: quick.value, due_date: todayISO(), priority: store.settings.default_priority }), "Task added for today");
    if (ok) { quick.value = ""; refreshView(); }
  });

  container.append(
    pageHead({ title: "Today", subtitle: formatLongDate(new Date()), actions: h("button", { class: "btn btn-primary", type: "button", onclick: () => openTaskForm({ defaults: { due_date: todayISO() } }) }, icon("plus", 16), "New task") }),
    h("div", { class: "quick-add" }, quick),
    h("div", { class: "grid main-side" },
      h("div", null,
        t.overdue.length ? [h("div", { class: "group-title danger" }, icon("alert", 15), "Overdue", h("span", { class: "n" }, t.overdue.length)), h("div", { class: "card flush", style: { padding: "6px", marginBottom: "18px" } }, taskList(t.overdue))] : null,
        h("div", { class: "group-title" }, "Scheduled today", h("span", { class: "n" }, t.scheduled.length)),
        h("div", { class: "card flush", style: { padding: "6px" } },
          t.scheduled.length ? taskList(t.scheduled) : emptyState({ compact: true, iconName: "today", title: t.done && !t.overdue.length ? "All done for today" : "Nothing scheduled", text: t.done && !t.overdue.length ? "You finished everything that was due. Nice work." : "Add a task above or set a due date of today on an existing one." }))),
      h("div", { class: "stack" },
        h("div", { class: "card" },
          h("div", { class: "today-progress" },
            progressRing({ value: t.progress, size: 92, stroke: 9, label: "done" }),
            h("div", { class: "nums" }, h("b", null, `${t.done} of ${t.done + t.remaining}`), h("span", null, "tasks finished today"), h("span", null, `${plural(t.remaining, "task")} remaining`)))),
        h("div", { class: "card" }, cardHead("Today’s priorities"),
          t.priorities.length ? h("div", { class: "task-list mini-list" }, t.priorities.map((x) => taskRow(x, { compact: true }))) : emptyState({ compact: true, iconName: "flag", title: "No high priorities", text: "High and critical tasks due today appear here." })),
        h("div", { class: "card" }, cardHead("Completed today", h("span", { class: "hint" }, t.completed.length)),
          t.completed.length ? h("div", { class: "task-list mini-list" }, t.completed.map((x) => taskRow(x, { compact: true }))) : emptyState({ compact: true, iconName: "check", title: "Nothing completed yet", text: "Finished tasks land here." })))));
}

export const route = { id: "today", title: "Today", render };
