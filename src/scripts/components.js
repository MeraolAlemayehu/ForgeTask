import { api } from "./tauri-api.js";
import { h } from "./ui.js";
import { icon } from "./icons.js";
import { priorityBadge, dueBadge, labelChips, statusBadge } from "./badges.js";
import { openTaskDetail, openTaskForm, deleteTaskFlow, toggleComplete } from "./task-form.js";

/** One task as a list row: completion toggle, title, labels, due date, priority. */
export function taskRow(task, { showStatus = false, compact = false } = {}) {
  const done = task.status === "completed";
  const open = () => openTaskDetail(task);
  const check = h("button", {
    class: `check ${done ? "on" : ""} pri-${task.priority}`, type: "button",
    "aria-label": done ? `Reopen ${task.title}` : `Complete ${task.title}`, "aria-pressed": String(done),
    onclick: (e) => { e.stopPropagation(); toggleComplete(task); },
  }, icon("check", 12));
  const chips = compact ? [] : labelChips(task);
  const meta = [showStatus ? statusBadge(task.status) : null, ...chips].filter(Boolean);
  return h("div", {
    class: `task ${done ? "done" : ""} ${task.status === "cancelled" ? "cancelled" : ""}`, tabindex: 0, role: "button", dataset: { id: task.id },
    onclick: open, onkeydown: (e) => { if (e.key === "Enter" && e.target === e.currentTarget) open(); },
  },
  check,
  h("div", { style: { minWidth: 0 } },
    h("div", { class: "title", title: task.title }, task.title),
    meta.length ? h("div", { class: "meta" }, meta) : null),
  h("div", { class: "side" },
    dueBadge(task),
    compact ? null : priorityBadge(task.priority),
    compact ? null : h("div", { class: "row-actions" },
      h("button", { class: "btn-icon btn", type: "button", "aria-label": "Edit task", onclick: (e) => { e.stopPropagation(); openTaskForm({ task }); } }, icon("edit", 16)),
      h("button", { class: "btn-icon btn danger", type: "button", "aria-label": "Delete task", onclick: (e) => { e.stopPropagation(); deleteTaskFlow(task); } }, icon("trash", 16))),
  ));
}

export function taskList(tasks, opts) {
  return h("div", { class: "task-list" }, tasks.map((t) => taskRow(t, opts)));
}

export function pageHead({ title, subtitle, actions }) {
  return h("div", { class: "page-head" },
    h("div", { class: "titles" }, h("h1", null, title), subtitle ? h("p", { class: "sub" }, subtitle) : null),
    actions ? h("div", { class: "actions" }, actions) : null);
}

export function cardHead(title, right) {
  return h("div", { class: "card-head" }, h("h2", null, title), right || null);
}

export { api };
