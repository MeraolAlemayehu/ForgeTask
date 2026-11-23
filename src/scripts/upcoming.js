import { api } from "./tauri-api.js";
import { h, clear, emptyState, plural } from "./ui.js";
import { icon } from "./icons.js";
import { taskList, pageHead } from "./components.js";
import { todayISO, addDaysISO, formatDate, dueInfo, fromISO, WEEKDAYS } from "./dates.js";
import { openTaskForm } from "./task-form.js";

let range = "week";
let custom = { from: "", to: "" };
const RANGES = [["tomorrow", "Tomorrow"], ["week", "Next 7 days"], ["month", "Next 30 days"], ["custom", "Custom range"]];

function bounds() {
  const tomorrow = addDaysISO(todayISO(), 1);
  if (range === "tomorrow") return [tomorrow, tomorrow];
  if (range === "week") return [tomorrow, addDaysISO(todayISO(), 7)];
  if (range === "month") return [tomorrow, addDaysISO(todayISO(), 30)];
  return [custom.from || tomorrow, custom.to || addDaysISO(tomorrow, 13)];
}

export async function render(container) {
  if (!custom.from) custom = { from: addDaysISO(todayISO(), 1), to: addDaysISO(todayISO(), 14) };
  const results = h("div");
  const tabs = h("div", { class: "segmented" });
  const customBox = h("div", { class: "custom" });

  const paintTabs = () => {
    clear(tabs);
    RANGES.forEach(([id, label]) => tabs.append(h("button", { type: "button", class: range === id ? "active" : "", onclick: () => { range = id; paintTabs(); load(); } }, label)));
    clear(customBox);
    if (range === "custom") {
      const from = h("input", { class: "input", type: "date", value: custom.from, "aria-label": "From date" });
      const to = h("input", { class: "input", type: "date", value: custom.to, "aria-label": "To date" });
      const onChange = () => { custom = { from: from.value, to: to.value }; load(); };
      from.addEventListener("change", onChange);
      to.addEventListener("change", onChange);
      customBox.append(from, "to", to);
    }
  };

  async function load() {
    const [from, to] = bounds();
    clear(results);
    if (from > to) { results.append(emptyState({ iconName: "calendar", title: "Check your dates", text: "The start of the range must not be after the end." })); return; }
    const tasks = await api.listTasks({ statuses: ["backlog", "todo", "in_progress"], due_from: from, due_to: to, sort_by: "due_date", descending: false });
    if (!tasks.length) {
      results.append(emptyState({ iconName: "upcoming", title: "Nothing due in this range", text: "Tasks with a due date in this period will appear here, grouped by day.", actionLabel: "New task", onAction: () => openTaskForm({ defaults: { due_date: from } }) }));
      return;
    }
    const groups = new Map();
    tasks.forEach((t) => groups.set(t.due_date, [...(groups.get(t.due_date) || []), t]));
    results.append(h("div", { class: "count muted", style: { margin: "0 4px 6px", fontSize: "12.5px" } }, `${plural(tasks.length, "task")} between ${formatDate(from)} and ${formatDate(to)}`));
    [...groups].forEach(([date, list]) => {
      const info = dueInfo(date);
      const weekday = WEEKDAYS[fromISO(date).getDay()];
      results.append(
        h("div", { class: "group-title" }, info.tone === "soon" && info.text === "Tomorrow" ? "Tomorrow" : weekday, h("span", { class: "sub" }, formatDate(date)), h("span", { class: "n" }, list.length)),
        h("div", { class: "card flush", style: { padding: "6px" } }, taskList(list)));
    });
  }

  container.append(
    pageHead({ title: "Upcoming", subtitle: "What’s coming up, in chronological order.", actions: h("button", { class: "btn btn-primary", type: "button", onclick: () => openTaskForm({ defaults: { due_date: bounds()[0] } }) }, icon("plus", 16), "New task") }),
    h("div", { class: "range-bar" }, tabs, customBox), results);
  paintTabs();
  await load();
}

export const route = { id: "upcoming", title: "Upcoming", render };
