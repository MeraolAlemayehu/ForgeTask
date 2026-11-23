// Global search palette (Ctrl+K).
import { api } from "./tauri-api.js";
import { h, openModal, clear, debounce, errorMessage } from "./ui.js";
import { icon } from "./icons.js";
import { priorityBadge, dueBadge } from "./badges.js";
import { openTaskDetail } from "./task-form.js";
import { navigate } from "./navigation.js";
import { presetSearch } from "./tasks.js";

let state = { scope: "open", sort: "updated_at" };
let active = null;

export function openSearch(initial = "") {
  if (active) { active.input.focus(); return; }
  let results = [];
  let sel = 0;
  let token = 0;

  const input = h("input", { type: "text", placeholder: "Search title, description, project, category or tag…", "aria-label": "Search tasks", value: initial });
  const list = h("div", { class: "palette-results", role: "listbox" });
  const foot = h("div", { class: "palette-foot" });

  const scopes = [["open", "Open"], ["completed", "Completed"], ["all", "All"]];
  const scopeBar = h("div", { class: "segmented" });
  const sortSel = h("select", { class: "select", style: { width: "auto", height: "30px", fontSize: "12.5px" }, "aria-label": "Sort results" },
    [["updated_at", "Recently updated"], ["due_date", "Due date"], ["priority", "Priority"], ["title", "Title"]].map(([v, l]) => h("option", { value: v, selected: v === state.sort }, l)));
  sortSel.addEventListener("change", () => { state.sort = sortSel.value; run(); });
  const paintScopes = () => {
    clear(scopeBar);
    scopes.forEach(([id, label]) => scopeBar.append(h("button", { type: "button", class: state.scope === id ? "active" : "", onclick: () => { state.scope = id; paintScopes(); run(); input.focus(); } }, label)));
  };
  paintScopes();

  const open = (task) => { m.close(); openTaskDetail(task); };
  const viewAll = () => { m.close(); presetSearch(input.value.trim()); navigate("tasks"); };

  const paint = () => {
    clear(list);
    if (!results.length) {
      list.append(h("div", { class: "empty compact" }, h("p", null, input.value.trim() ? "No tasks match your search." : "Nothing here yet. Create a task with Ctrl+N.")));
    }
    results.forEach((t, i) => list.append(
      h("div", { class: `palette-item ${i === sel ? "sel" : ""}`, role: "option", "aria-selected": String(i === sel), onclick: () => open(t), onmousemove: () => { if (sel !== i) { sel = i; paintSel(); } } },
        h("span", { class: `check ${t.status === "completed" ? "on" : ""}`, style: { pointerEvents: "none" } }, icon("check", 12)),
        h("div", { class: "t" }, h("b", null, t.title), h("small", null, [t.project_name, t.category_name, ...t.tags.map((g) => `#${g.name}`)].filter(Boolean).join(" · ") || "No project")),
        dueBadge(t), priorityBadge(t.priority))));
    clear(foot).append(
      h("span", null, `${results.length}${results.length === 50 ? "+" : ""} result${results.length === 1 ? "" : "s"}`),
      h("span", { class: "spacer" }),
      h("span", null, h("kbd", null, "↑↓"), " navigate"), h("span", null, h("kbd", null, "Enter"), " open"),
      h("button", { class: "btn btn-sm", type: "button", onclick: viewAll }, "View in My Tasks"));
  };
  const paintSel = () => {
    [...list.children].forEach((el, i) => { el.classList.toggle("sel", i === sel); el.setAttribute("aria-selected", String(i === sel)); if (i === sel) el.scrollIntoView({ block: "nearest" }); });
  };

  async function run() {
    const my = ++token;
    const q = input.value.trim();
    const filter = {
      search: q || null, limit: 50, sort_by: state.sort, descending: state.sort === "updated_at" || state.sort === "priority",
      statuses: state.scope === "open" ? ["backlog", "todo", "in_progress"] : state.scope === "completed" ? ["completed"] : [],
    };
    try {
      const r = await api.listTasks(filter);
      if (my !== token) return;
      results = r;
      sel = 0;
      paint();
    } catch (e) {
      if (my !== token) return;
      clear(list).append(h("div", { class: "error-box" }, errorMessage(e)));
    }
  }

  input.addEventListener("input", debounce(run, 120));
  input.addEventListener("keydown", (e) => {
    if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      e.preventDefault();
      if (results.length) { sel = (sel + (e.key === "ArrowDown" ? 1 : -1) + results.length) % results.length; paintSel(); }
    } else if (e.key === "Enter") {
      e.preventDefault();
      if (e.ctrlKey || e.metaKey) viewAll();
      else if (results[sel]) open(results[sel]);
    }
  });

  const m = openModal({
    size: "wide", className: "palette",
    body: h("div", null, h("div", { class: "palette-input" }, icon("search", 20), input), h("div", { class: "palette-filters" }, scopeBar, h("span", { class: "spacer" }), sortSel), list, foot),
    onClose: () => { active = null; },
  });
  m.el.style.maxHeight = "none";
  active = { input };
  input.focus();
  run();
}
