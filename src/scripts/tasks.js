import { api } from "./tauri-api.js";
import { h, clear, debounce, emptyState, plural, errorBox } from "./ui.js";
import { icon } from "./icons.js";
import { store } from "./state.js";
import { taskList, pageHead } from "./components.js";
import { STATUSES, PRIORITIES } from "./badges.js";
import { openTaskForm } from "./task-form.js";
import { todayISO, addDaysISO } from "./dates.js";

const DEFAULTS = { search: "", status: "open", priority: "", project: "", category: "", tag: "", due: "", sort: "due_date", desc: false };
let F = { ...DEFAULTS };

/** Used by the search palette to open My Tasks with a query. */
export function presetSearch(q) {
  F = { ...DEFAULTS, search: q, status: "all" };
}

export function presetStatus(status) {
  F = { ...DEFAULTS, status };
}

function toFilter() {
  const f = { search: F.search || null, sort_by: F.sort, descending: F.desc };
  if (F.status === "open") f.statuses = ["backlog", "todo", "in_progress"];
  else if (F.status !== "all") f.statuses = [F.status];
  if (F.priority) f.priorities = [F.priority];
  if (F.project) f.project_id = F.project;
  if (F.category) f.category_id = F.category;
  if (F.tag) f.tag_id = F.tag;
  const t = todayISO();
  if (F.due === "overdue") f.overdue_only = true;
  else if (F.due === "today") Object.assign(f, { due_from: t, due_to: t });
  else if (F.due === "week") Object.assign(f, { due_from: t, due_to: addDaysISO(t, 7) });
  else if (F.due === "none") f.no_due_date = true;
  return f;
}

const isFiltered = () => JSON.stringify({ ...F, sort: 0, desc: 0 }) !== JSON.stringify({ ...DEFAULTS, sort: 0, desc: 0 });

export async function render(container) {
  const results = h("div");
  const count = h("span", { class: "count" });
  let loadToken = 0;

  const sel = (key, options, label) => {
    const el = h("select", { class: "select", "aria-label": label }, options.map(([v, l]) => h("option", { value: v, selected: F[key] === v }, l)));
    el.addEventListener("change", () => { F[key] = el.value; load(); });
    return el;
  };
  const search = h("input", { class: "input", type: "search", placeholder: "Search tasks…", value: F.search, "aria-label": "Search tasks" });
  search.addEventListener("input", debounce(() => { F.search = search.value; load(); }, 150));
  const dirBtn = h("button", { class: "btn btn-icon", type: "button", title: "Toggle sort direction", "aria-label": "Toggle sort direction", style: { border: "1px solid var(--border-strong)" } });
  const paintDir = () => { clear(dirBtn).append(icon(F.desc ? "arrowDown" : "arrowUp", 16)); };
  dirBtn.addEventListener("click", () => { F.desc = !F.desc; paintDir(); load(); });
  paintDir();

  const toolbar = h("div", { class: "toolbar" },
    h("div", { class: "search" }, icon("search", 16), search),
    sel("status", [["open", "Open tasks"], ["all", "All statuses"], ...STATUSES.map((s) => [s.id, s.label])], "Status"),
    sel("priority", [["", "Any priority"], ...PRIORITIES.map((p) => [p.id, p.label])], "Priority"),
    sel("due", [["", "Any date"], ["overdue", "Overdue"], ["today", "Due today"], ["week", "Next 7 days"], ["none", "No due date"]], "Due date"),
    sel("project", [["", "All projects"], ["none", "No project"], ...store.projects.map((p) => [p.id, p.name])], "Project"),
    sel("category", [["", "All categories"], ["none", "No category"], ...store.categories.map((c) => [c.id, c.name])], "Category"),
    sel("tag", [["", "All tags"], ...store.tags.map((t) => [t.id, `#${t.name}`])], "Tag"),
    sel("sort", [["due_date", "Sort: Due date"], ["priority", "Sort: Priority"], ["created_at", "Sort: Created"], ["updated_at", "Sort: Updated"], ["title", "Sort: Title"], ["status", "Sort: Status"]], "Sort by"),
    dirBtn, count);

  async function load() {
    const my = ++loadToken;
    try {
      const tasks = await api.listTasks(toFilter());
      if (my !== loadToken) return;
      count.textContent = plural(tasks.length, "task");
      clear(results);
      if (tasks.length) results.append(h("div", { class: "card flush", style: { padding: "6px" } }, taskList(tasks, { showStatus: F.status === "all" || F.status === "open" })));
      else if (isFiltered()) results.append(emptyState({ iconName: "search", title: "No matching tasks", text: "Try a different search or loosen the filters.", actionLabel: null }), h("div", { style: { textAlign: "center" } }, h("button", { class: "btn", type: "button", onclick: () => { F = { ...DEFAULTS, sort: F.sort, desc: F.desc }; render(clear(container)); } }, "Clear filters")));
      else results.append(emptyState({ iconName: "tasks", title: "No tasks yet", text: "Capture what you need to do. Press Ctrl+N from anywhere.", actionLabel: "Create your first task", onAction: () => openTaskForm() }));
    } catch (e) {
      if (my === loadToken) clear(results).append(errorBox(e));
    }
  }

  container.append(
    pageHead({ title: "My Tasks", subtitle: "Search, filter and sort everything you’re working on.", actions: h("button", { class: "btn btn-primary", type: "button", onclick: () => openTaskForm() }, icon("plus", 16), "New task") }),
    toolbar, results);
  await load();
}

export const route = { id: "tasks", title: "My Tasks", render };
