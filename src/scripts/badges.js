import { h } from "./ui.js";
import { icon } from "./icons.js";
import { dueInfo } from "./dates.js";

export const STATUSES = [
  { id: "backlog", label: "Backlog" },
  { id: "todo", label: "To Do" },
  { id: "in_progress", label: "In Progress" },
  { id: "completed", label: "Completed" },
  { id: "cancelled", label: "Cancelled" },
];
export const PRIORITIES = [
  { id: "low", label: "Low" },
  { id: "medium", label: "Medium" },
  { id: "high", label: "High" },
  { id: "critical", label: "Critical" },
];
export const PROJECT_STATUSES = [
  { id: "active", label: "Active" },
  { id: "on_hold", label: "On hold" },
  { id: "completed", label: "Completed" },
  { id: "archived", label: "Archived" },
];

const label = (list, id) => (list.find((x) => x.id === id) || { label: id }).label;
export const statusLabel = (id) => label(STATUSES, id);
export const priorityLabel = (id) => label(PRIORITIES, id);
export const projectStatusLabel = (id) => label(PROJECT_STATUSES, id);
export const isOpen = (t) => ["backlog", "todo", "in_progress"].includes(t.status);
export const cssVarFor = (kind, id) => `var(--${kind === "priority" ? "p" : "s"}-${id})`;

export const priorityBadge = (p) => h("span", { class: `pri pri-${p}`, title: `${priorityLabel(p)} priority` }, icon("flag", 13), priorityLabel(p));
export const statusBadge = (s) => h("span", { class: `status-badge st-${s}` }, statusLabel(s));

export function chip(text, color, { tinted = true, title } = {}) {
  return h("span", { class: `chip ${tinted && color ? "tinted" : ""}`, style: color ? { "--c": color } : null, title: title || text }, color && !tinted ? h("span", { class: "dot" }) : null, h("span", null, text));
}

export function dueBadge(task) {
  if (!task.due_date) return null;
  const done = task.status === "completed" || task.status === "cancelled";
  const info = dueInfo(task.due_date, done);
  return h("span", { class: `due ${info.tone}`, title: task.due_date }, icon(info.tone === "overdue" ? "alert" : "clock", 13), info.text);
}

export function labelChips(task, { max = 3 } = {}) {
  const out = [];
  if (task.project_name) out.push(h("span", { class: "chip", title: `Project: ${task.project_name}` }, h("span", { class: "dot", style: { "--c": task.project_color } }), h("span", null, task.project_name)));
  if (task.category_name) out.push(chip(task.category_name, task.category_color, { title: `Category: ${task.category_name}` }));
  task.tags.slice(0, max).forEach((t) => out.push(h("span", { class: "chip", title: `Tag: ${t.name}` }, h("span", { style: { color: t.color, fontWeight: 700 } }, "#"), h("span", null, t.name))));
  if (task.tags.length > max) out.push(h("span", { class: "chip" }, `+${task.tags.length - max}`));
  return out;
}
