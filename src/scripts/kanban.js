import { api } from "./tauri-api.js";
import { h, clear, attempt, errorBox } from "./ui.js";
import { icon } from "./icons.js";
import { store, refreshView } from "./state.js";
import { pageHead } from "./components.js";
import { priorityBadge, dueBadge } from "./badges.js";
import { openTaskForm, openTaskDetail } from "./task-form.js";
import { presetStatus } from "./tasks.js";

const COLUMNS = [
  { id: "backlog", label: "Backlog" },
  { id: "todo", label: "To Do" },
  { id: "in_progress", label: "In Progress" },
  { id: "completed", label: "Completed" },
];
let projectFilter = "";
const COMPLETED_LIMIT = 30;

/** Position between two neighbours so a card can be inserted without renumbering the rest. */
export function positionBetween(before, after) {
  if (before == null && after == null) return 1024;
  if (before == null) return after / 2;
  if (after == null) return before + 1024;
  return (before + after) / 2;
}

export async function render(container) {
  const base = { project_id: projectFilter || null };
  const [active, finished] = await Promise.all([
    api.listTasks({ ...base, statuses: ["backlog", "todo", "in_progress"], sort_by: "position" }),
    // Only the most recent completions are shown so the board stays fast as history grows.
    api.listTasks({ ...base, statuses: ["completed"], sort_by: "updated_at", descending: true, limit: COMPLETED_LIMIT }),
  ]);
  const tasks = [...active, ...finished];
  const completedTruncated = finished.length >= COMPLETED_LIMIT;
  const byId = new Map(tasks.map((t) => [t.id, t]));

  const projectSel = h("select", { class: "select", "aria-label": "Filter by project", style: { width: "auto", minWidth: "170px" } },
    h("option", { value: "" }, "All projects"), h("option", { value: "none", selected: projectFilter === "none" }, "No project"),
    store.projects.map((p) => h("option", { value: p.id, selected: p.id === projectFilter }, p.name)));
  projectSel.addEventListener("change", () => { projectFilter = projectSel.value; refreshView(); });

  // Keyboard alternative to dragging: Alt+Left / Alt+Right moves the focused card one column over.
  const moveByKeyboard = async (task, dir) => {
    const next = COLUMNS[COLUMNS.findIndex((c) => c.id === task.status) + dir];
    if (!next) return;
    const inTarget = tasks.filter((x) => x.status === next.id).map((x) => x.position);
    const position = positionBetween(inTarget.length ? Math.max(...inTarget) : null, null);
    if (await attempt(() => api.moveTask(task.id, next.id, position))) refreshView();
  };

  let dragging = null;
  const dropLine = h("div", { class: "drop-line" });
  const clearOver = () => { document.querySelectorAll(".kcol.over").forEach((c) => c.classList.remove("over")); dropLine.remove(); };

  const card = (t) => {
    const el = h("div", {
      class: `kcard ${t.status === "completed" ? "done" : ""}`, draggable: true, tabindex: 0, role: "button", dataset: { id: t.id },
      onclick: () => openTaskDetail(t),
      onkeydown: (e) => {
        if (e.key === "Enter") openTaskDetail(t);
        else if (e.altKey && (e.key === "ArrowRight" || e.key === "ArrowLeft")) { e.preventDefault(); moveByKeyboard(t, e.key === "ArrowRight" ? 1 : -1); }
      },
    },
    h("div", { class: "t" }, t.title),
    h("div", { class: "m" }, priorityBadge(t.priority), dueBadge(t), h("span", { class: "spacer" }),
      t.project_name ? h("span", { class: "chip", title: t.project_name }, h("span", { class: "dot", style: { "--c": t.project_color } }), h("span", null, t.project_name)) : null));
    el.addEventListener("dragstart", (e) => {
      dragging = t;
      e.dataTransfer.effectAllowed = "move";
      e.dataTransfer.setData("text/plain", t.id);
      setTimeout(() => el.classList.add("dragging"), 0);
    });
    el.addEventListener("dragend", () => { el.classList.remove("dragging"); dragging = null; clearOver(); });
    return el;
  };

  const column = (col) => {
    const items = tasks.filter((t) => t.status === col.id);
    const bodyEl = h("div", { class: "kcol-body", dataset: { status: col.id } }, items.map(card));
    if (!items.length) bodyEl.append(h("div", { class: "kcol-empty" }, "Drop tasks here"));
    const more = col.id === "completed" && completedTruncated
      ? h("a", { class: "card-link", href: "#/tasks", style: { textAlign: "center", padding: "6px" }, onclick: () => presetStatus("completed") }, `Latest ${COMPLETED_LIMIT} shown · view all`)
      : null;
    const colEl = h("div", { class: "kcol", dataset: { status: col.id } },
      h("div", { class: "kcol-head", style: { "--c": `var(--s-${col.id})` } }, h("i"), col.label, h("span", { class: "n" }, items.length),
        h("button", { class: "btn btn-icon", type: "button", title: `Add to ${col.label}`, "aria-label": `Add task to ${col.label}`, onclick: () => openTaskForm({ defaults: { status: col.id, project_id: projectFilter && projectFilter !== "none" ? projectFilter : "" } }) }, icon("plus", 15))),
      bodyEl, more);

    const slot = (y) => {
      const cards = [...bodyEl.querySelectorAll(".kcard:not(.dragging)")];
      const after = cards.find((c) => y < c.getBoundingClientRect().top + c.offsetHeight / 2);
      return { cards, after };
    };
    bodyEl.addEventListener("dragover", (e) => {
      if (!dragging) return;
      e.preventDefault();
      e.dataTransfer.dropEffect = "move";
      colEl.classList.add("over");
      const { after } = slot(e.clientY);
      const empty = bodyEl.querySelector(".kcol-empty");
      if (empty) empty.remove();
      if (after) bodyEl.insertBefore(dropLine, after); else bodyEl.append(dropLine);
    });
    colEl.addEventListener("dragleave", (e) => {
      if (!colEl.contains(e.relatedTarget)) { colEl.classList.remove("over"); dropLine.remove(); }
    });
    bodyEl.addEventListener("drop", async (e) => {
      if (!dragging) return;
      e.preventDefault();
      const moved = dragging;
      const { cards, after } = slot(e.clientY);
      const idx = after ? cards.indexOf(after) : cards.length;
      const before = idx > 0 ? byId.get(cards[idx - 1].dataset.id) : null;
      const next = after ? byId.get(after.dataset.id) : null;
      const position = positionBetween(before ? before.position : null, next ? next.position : null);
      clearOver();
      dragging = null;
      const ok = await attempt(() => api.moveTask(moved.id, col.id, position));
      if (ok) refreshView(); else refreshView();
    });
    return colEl;
  };

  container.append(
    pageHead({
      title: "Kanban Board", subtitle: "Drag cards between columns, or focus a card and press Alt+←/→. Every move is saved immediately.",
      actions: [projectSel, h("button", { class: "btn btn-primary", type: "button", onclick: () => openTaskForm({ defaults: { project_id: projectFilter && projectFilter !== "none" ? projectFilter : "" } }) }, icon("plus", 16), "New task")],
    }),
    h("div", { class: "kanban" }, COLUMNS.map(column)),
    h("p", { class: "faint", style: { fontSize: "12px", marginTop: "10px" } }, "Cancelled tasks are hidden from the board; find them in My Tasks."));
}

export const route = { id: "kanban", title: "Kanban Board", render };
