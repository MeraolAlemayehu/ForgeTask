import { api } from "./tauri-api.js";
import { h, clear, openModal, attempt, toast, confirmDialog, emptyState, field, colorPicker, errorMessage, plural } from "./ui.js";
import { icon } from "./icons.js";
import { refreshView } from "./state.js";
import { pageHead, taskList, cardHead } from "./components.js";
import { PROJECT_STATUSES, projectStatusLabel } from "./badges.js";
import { progressRing } from "./charts.js";
import { openTaskForm } from "./task-form.js";
import { navigate } from "./navigation.js";
import { formatDate, diffDays, todayISO } from "./dates.js";

let filter = "active";

export function openProjectForm(project = null) {
  const editing = Boolean(project);
  const p = project ? project : { name: "", description: "", color: "#8B7CFF", status: "active", start_date: "", target_date: "" };
  const name = h("input", { class: "input", value: p.name, maxLength: 100, placeholder: "e.g. Website redesign", autofocus: true, "aria-label": "Project name" });
  const nameErr = h("div", { class: "field-error" });
  const desc = h("textarea", { class: "textarea", rows: 3, placeholder: "What is this project about?" }, p.description || "");
  const status = h("select", { class: "select" }, PROJECT_STATUSES.map((s) => h("option", { value: s.id, selected: s.id === p.status }, s.label)));
  const start = h("input", { class: "input", type: "date", value: p.start_date || "" });
  const target = h("input", { class: "input", type: "date", value: p.target_date || "" });
  const color = colorPicker(p.color);

  const save = async () => {
    nameErr.textContent = "";
    if (!name.value.trim()) { nameErr.textContent = "Give the project a name"; name.classList.add("invalid"); name.focus(); return; }
    const input = { name: name.value, description: desc.value, color: color.value, status: status.value, start_date: start.value || null, target_date: target.value || null };
    const r = await attempt(() => (editing ? api.updateProject(project.id, input) : api.createProject(input)), editing ? "Project saved" : "Project created");
    if (r) { modal.close(); refreshView(); if (!editing && r.id) navigate(`projects/${r.id}`); }
  };
  const modal = openModal({
    title: editing ? "Edit project" : "New project",
    body: h("div", { class: "stack", style: { gap: "14px" } },
      field("Name", name, nameErr), field("Description", desc),
      h("div", { class: "form-grid" }, field("Status", status), h("div", { class: "field" }, h("label", null, "Color"), color.el), field("Start date", start), field("Target completion", target))),
    footer: [
      editing ? h("button", { class: "btn btn-danger", type: "button", onclick: async () => { if (await deleteProject(project)) modal.close(); } }, icon("trash", 15), "Delete") : null,
      h("span", { class: "spacer" }),
      h("button", { class: "btn", type: "button", onclick: () => modal.close() }, "Cancel"),
      h("button", { class: "btn btn-primary", type: "button", onclick: save }, editing ? "Save changes" : "Create project")],
  });
  modal.el.addEventListener("keydown", (e) => { if (e.key === "Enter" && e.target === name) { e.preventDefault(); save(); } });
}

async function deleteProject(p) {
  const ok = await confirmDialog({ title: "Delete project?", message: `“${p.name}” will be removed. Its ${plural(p.total, "task")} will be kept, just no longer linked to a project.`, confirmText: "Delete project", danger: true });
  if (!ok) return false;
  const done = await attempt(() => api.deleteProject(p.id), "Project deleted");
  if (done) { navigate("projects"); refreshView(); }
  return Boolean(done);
}

function targetNote(p) {
  if (!p.target_date) return null;
  if (p.status === "completed") return `Target ${formatDate(p.target_date)}`;
  const n = diffDays(p.target_date, todayISO());
  return n < 0 ? `${-n} days past target` : n === 0 ? "Target is today" : `${n} days to target`;
}

function projectCard(p) {
  const counted = p.total - p.cancelled;
  return h("div", { class: "card pcard", style: { "--c": p.color }, tabindex: 0, role: "link", onclick: () => navigate(`projects/${p.id}`), onkeydown: (e) => e.key === "Enter" && navigate(`projects/${p.id}`) },
    h("div", { class: "top" }, h("div", { class: "grow" }, h("h3", null, p.name)), h("span", { class: `status-badge ${p.status === "completed" ? "st-completed" : p.status === "active" ? "st-in_progress" : "st-backlog"}` }, projectStatusLabel(p.status))),
    h("p", { class: "desc" }, p.description || "No description"),
    h("div", { class: "bar thick", style: { "--c": p.color } }, h("i", { style: { width: `${p.progress}%` } })),
    h("div", { class: "nums" },
      h("div", null, h("b", null, p.total), h("span", null, "Total")), h("div", null, h("b", null, p.completed), h("span", null, "Done")),
      h("div", null, h("b", null, p.remaining), h("span", null, "Left")), h("div", { class: p.overdue ? "bad" : "" }, h("b", null, p.overdue), h("span", null, "Overdue"))),
    h("div", { class: "foot" }, h("span", null, `${Math.round(p.progress)}% of ${counted} tasks`), h("span", null, targetNote(p) || "")));
}

async function renderList(container) {
  const all = await api.listProjects();
  const FILTERS = [["active", "Active", (p) => p.status === "active" || p.status === "on_hold"], ["completed", "Completed", (p) => p.status === "completed"], ["archived", "Archived", (p) => p.status === "archived"], ["all", "All", () => true]];
  const grid = h("div");
  const tabs = h("div", { class: "segmented" });
  const paint = () => {
    clear(tabs);
    FILTERS.forEach(([id, label, fn]) => tabs.append(h("button", { type: "button", class: filter === id ? "active" : "", onclick: () => { filter = id; paint(); } }, `${label} `, h("span", { class: "faint" }, all.filter(fn).length))));
    const match = FILTERS.find((f) => f[0] === filter)[2];
    const list = all.filter(match);
    clear(grid);
    if (!list.length) grid.append(emptyState({ iconName: "projects", title: all.length ? "No projects here" : "No projects yet", text: all.length ? "Try another filter." : "Projects group related tasks and show how far along they are.", actionLabel: all.length ? null : "Create a project", onAction: () => openProjectForm() }));
    else grid.append(h("div", { class: "proj-grid" }, list.map(projectCard)));
  };
  container.append(pageHead({ title: "Projects", subtitle: "Group tasks into goals and track progress.", actions: [tabs, h("button", { class: "btn btn-primary", type: "button", onclick: () => openProjectForm() }, icon("plus", 16), "New project")] }), grid);
  paint();
}

async function renderDetail(container, id) {
  const [p, tasks] = await Promise.all([api.getProject(id), api.listTasks({ project_id: id, sort_by: "due_date" })]);
  const open = tasks.filter((t) => ["backlog", "todo", "in_progress"].includes(t.status));
  const done = tasks.filter((t) => t.status === "completed");
  const cancelled = tasks.filter((t) => t.status === "cancelled");
  container.append(
    h("a", { class: "back-link", href: "#/projects" }, icon("chevL", 14), "All projects"),
    pageHead({
      title: p.name, subtitle: p.description || `${projectStatusLabel(p.status)} project`,
      actions: [h("button", { class: "btn", type: "button", onclick: () => openProjectForm(p) }, icon("edit", 15), "Edit"), h("button", { class: "btn btn-primary", type: "button", onclick: () => openTaskForm({ defaults: { project_id: p.id } }) }, icon("plus", 16), "Add task")],
    }),
    h("div", { class: "grid main-side" },
      h("div", { class: "stack" },
        h("div", null, h("div", { class: "group-title" }, "Remaining", h("span", { class: "n" }, open.length)),
          h("div", { class: "card flush", style: { padding: "6px" } }, open.length ? taskList(open, { showStatus: true }) : emptyState({ compact: true, iconName: "check", title: tasks.length ? "Nothing left to do" : "No tasks yet", text: tasks.length ? "Every task in this project is finished." : "Add the first task to get this project moving.", actionLabel: tasks.length ? null : "Add task", onAction: () => openTaskForm({ defaults: { project_id: p.id } }) }))),
        done.length ? h("div", null, h("div", { class: "group-title" }, "Completed", h("span", { class: "n" }, done.length)), h("div", { class: "card flush", style: { padding: "6px" } }, taskList(done))) : null,
        cancelled.length ? h("div", null, h("div", { class: "group-title" }, "Cancelled", h("span", { class: "n" }, cancelled.length)), h("div", { class: "card flush", style: { padding: "6px" } }, taskList(cancelled))) : null),
      h("div", { class: "card", style: { alignSelf: "start" } }, cardHead("Progress"),
        h("div", { class: "proj-hero" }, progressRing({ value: p.progress, size: 116, stroke: 10, label: "done" }),
          h("div", { class: "kpi-split", style: { flexDirection: "column", gap: "10px" } },
            h("div", null, h("b", null, p.completed), h("span", null, "completed")), h("div", null, h("b", null, p.remaining), h("span", null, "remaining")),
            h("div", null, h("b", { style: { color: p.overdue ? "var(--danger)" : "inherit" } }, p.overdue), h("span", null, "overdue")))),
        h("dl", { class: "kv", style: { marginTop: "18px" } },
          h("dt", null, "Status"), h("dd", null, projectStatusLabel(p.status)),
          h("dt", null, "Start"), h("dd", null, p.start_date ? formatDate(p.start_date) : "Not set"),
          h("dt", null, "Target"), h("dd", null, p.target_date ? `${formatDate(p.target_date)}${targetNote(p) ? ` · ${targetNote(p)}` : ""}` : "Not set")))));
}

export async function render(container, params) {
  if (params && params[0]) return renderDetail(container, params[0]);
  return renderList(container);
}

export const route = { id: "projects", title: "Projects", render };
