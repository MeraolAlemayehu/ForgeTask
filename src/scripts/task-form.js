// Task creation / editing dialog and the read-only detail dialog.
import { api } from "./tauri-api.js";
import { h, openModal, toast, attempt, confirmDialog, field, errorMessage, clear } from "./ui.js";
import { icon } from "./icons.js";
import { store, refreshView } from "./state.js";
import { STATUSES, PRIORITIES, priorityLabel, statusBadge, priorityBadge, chip, isOpen } from "./badges.js";
import { todayISO, addDaysISO, formatDate, formatTimestamp } from "./dates.js";

function tagPicker(initialIds) {
  const selected = initialIds.map((id) => store.tags.find((t) => t.id === id)).filter(Boolean).map((t) => ({ id: t.id, name: t.name, color: t.color }));
  let highlight = 0;
  const wrap = h("div", { class: "tag-picker" });
  const input = h("input", { type: "text", placeholder: "Add tag…", "aria-label": "Add tag", maxLength: 40 });
  let suggestBox = null;

  const suggestions = () => {
    const q = input.value.trim().toLowerCase();
    return store.tags.filter((t) => !selected.some((s) => s.id === t.id) && (!q || t.name.toLowerCase().includes(q))).slice(0, 8);
  };
  const add = (tag) => {
    if (selected.some((t) => t.name.toLowerCase() === tag.name.toLowerCase())) return;
    selected.push(tag);
    input.value = "";
    highlight = 0;
    paint();
    input.focus();
  };
  const commitTyped = () => {
    const name = input.value.trim().replace(/,$/, "").trim();
    if (!name) return false;
    const list = suggestions();
    const exact = store.tags.find((t) => t.name.toLowerCase() === name.toLowerCase());
    if (exact) add({ id: exact.id, name: exact.name, color: exact.color });
    else if (list[highlight] && !input.dataset.literal) add({ id: list[highlight].id, name: list[highlight].name, color: list[highlight].color });
    else add({ id: null, name, color: "#8B7CFF" });
    return true;
  };
  function paint() {
    clear(wrap);
    selected.forEach((t, i) =>
      wrap.append(
        h("span", { class: "chip tinted removable", style: { "--c": t.color } }, h("span", null, `#${t.name}`), h("button", { type: "button", "aria-label": `Remove ${t.name}`, onclick: () => (selected.splice(i, 1), paint()) }, icon("x", 10))),
      ),
    );
    wrap.append(input);
    suggestBox && suggestBox.remove();
    suggestBox = null;
    const list = document.activeElement === input ? suggestions() : [];
    const typed = input.value.trim();
    const canCreate = typed && !store.tags.some((t) => t.name.toLowerCase() === typed.toLowerCase()) && !selected.some((t) => t.name.toLowerCase() === typed.toLowerCase());
    if (list.length || canCreate) {
      suggestBox = h("div", { class: "tag-suggest" },
        list.map((t, i) => h("button", { type: "button", class: i === highlight ? "sel" : "", onmousedown: (e) => (e.preventDefault(), add({ id: t.id, name: t.name, color: t.color })) }, h("span", { style: { color: t.color, fontWeight: 700 } }, "#"), t.name)),
        canCreate ? h("button", { type: "button", onmousedown: (e) => (e.preventDefault(), add({ id: null, name: typed, color: "#8B7CFF" })) }, icon("plus", 14), `Create “${typed}”`) : null,
      );
      wrap.append(suggestBox);
    }
  }
  input.addEventListener("input", () => { highlight = 0; delete input.dataset.literal; paint(); input.focus(); });
  input.addEventListener("focus", paint);
  input.addEventListener("blur", () => setTimeout(() => { suggestBox && suggestBox.remove(); suggestBox = null; }, 100));
  input.addEventListener("keydown", (e) => {
    if (e.key === "Enter" || e.key === ",") {
      if (input.value.trim()) { e.preventDefault(); e.stopPropagation(); commitTyped(); }
    } else if (e.key === "Backspace" && !input.value && selected.length) {
      selected.pop();
      paint();
      input.focus();
    } else if (e.key === "ArrowDown" || e.key === "ArrowUp") {
      const n = suggestions().length;
      if (n) { e.preventDefault(); highlight = (highlight + (e.key === "ArrowDown" ? 1 : -1) + n) % n; const v = input.value; paint(); input.focus(); input.value = v; }
    }
  });
  paint();

  return {
    el: wrap,
    /** Creates any brand-new tags and returns the final list of tag ids. */
    async resolveIds() {
      if (input.value.trim()) commitTyped();
      const ids = [];
      for (const t of selected) {
        if (t.id) ids.push(t.id);
        else {
          const existing = store.tags.find((x) => x.name.toLowerCase() === t.name.toLowerCase());
          ids.push(existing ? existing.id : (await api.createTag({ name: t.name, color: t.color })).id);
        }
      }
      return ids;
    },
  };
}

/** Opens the create / edit dialog. `defaults` can preset due_date, project_id, status, etc. */
export function openTaskForm({ task = null, defaults = {} } = {}) {
  const editing = Boolean(task);
  const init = {
    title: "", description: "", status: "todo", priority: store.settings.default_priority || "medium",
    due_date: "", project_id: "", category_id: "", tag_ids: [], ...defaults, ...(task || {}),
  };
  let priority = init.priority;

  const title = h("input", { class: "input", type: "text", value: init.title, placeholder: "What needs doing?", maxLength: 200, autofocus: true, "aria-label": "Title" });
  const titleError = h("div", { class: "field-error" });
  const description = h("textarea", { class: "textarea", placeholder: "Notes, links, context…", maxLength: 10000, rows: 4 }, init.description || "");
  const status = h("select", { class: "select" }, STATUSES.map((s) => h("option", { value: s.id, selected: s.id === init.status }, s.label)));
  const due = h("input", { class: "input", type: "date", value: init.due_date || "" });
  const projectOptions = store.projects.filter((p) => p.status !== "archived" || p.id === init.project_id);
  const project = h("select", { class: "select" }, h("option", { value: "" }, "No project"), projectOptions.map((p) => h("option", { value: p.id, selected: p.id === init.project_id }, p.name)));
  const category = h("select", { class: "select" }, h("option", { value: "" }, "No category"), store.categories.map((c) => h("option", { value: c.id, selected: c.id === init.category_id }, c.name)));
  const picker = tagPicker(init.tag_ids || (init.tags || []).map((t) => t.id));

  const priButtons = h("div", { class: "seg-pri", role: "radiogroup", "aria-label": "Priority" });
  const paintPri = () => {
    clear(priButtons);
    PRIORITIES.forEach((p) => priButtons.append(h("button", { type: "button", role: "radio", "aria-checked": String(priority === p.id), class: `${priority === p.id ? "on" : ""} pri-${p.id}`, style: { "--c": `var(--p-${p.id})` }, onclick: () => ((priority = p.id), paintPri()) }, icon("flag", 13), p.label)));
  };
  paintPri();

  const quick = h("div", { class: "quick-dates" },
    [["Today", 0], ["Tomorrow", 1], ["In a week", 7], ["Clear", null]].map(([label, n]) =>
      h("button", { type: "button", onclick: () => (due.value = n === null ? "" : addDaysISO(todayISO(), n)) }, label)));

  const body = h("div", { class: "stack", style: { gap: "14px" } },
    field("Title", title, titleError),
    field("Description", description),
    h("div", { class: "form-grid" },
      field("Status", status),
      h("div", { class: "field" }, h("label", null, "Due date"), due, quick),
      h("div", { class: "field span-2" }, h("label", null, "Priority"), priorityButtonsWrap(priButtons)),
      field("Project", project),
      field("Category", category),
      h("div", { class: "field span-2" }, h("label", null, "Tags"), picker.el),
    ),
  );
  function priorityButtonsWrap(el) { return el; }

  let saving = false;
  const save = async () => {
    if (saving) return;
    titleError.textContent = "";
    title.classList.remove("invalid");
    if (!title.value.trim()) {
      titleError.textContent = "Give the task a title";
      title.classList.add("invalid");
      title.focus();
      return;
    }
    saving = true;
    saveBtn.classList.add("loading");
    try {
      const tag_ids = await picker.resolveIds();
      const input = {
        title: title.value, description: description.value, status: status.value, priority,
        due_date: due.value || null, project_id: project.value || null, category_id: category.value || null, tag_ids,
      };
      if (editing) await api.updateTask(task.id, input);
      else await api.createTask(input);
      toast(editing ? "Task saved" : "Task created");
      modal.close();
      refreshView();
    } catch (e) {
      toast(errorMessage(e), "error");
    } finally {
      saving = false;
      saveBtn.classList.remove("loading");
    }
  };

  const saveBtn = h("button", { class: "btn btn-primary", type: "button", onclick: save }, editing ? "Save changes" : "Create task");
  const modal = openModal({
    title: editing ? "Edit task" : "New task",
    body,
    footer: [
      editing ? h("button", { class: "btn btn-danger", type: "button", onclick: async () => { if (await deleteTaskFlow(task)) modal.close(); } }, icon("trash", 15), "Delete") : null,
      h("span", { class: "spacer" }),
      h("button", { class: "btn", type: "button", onclick: () => modal.close() }, "Cancel"),
      saveBtn,
    ],
  });
  modal.el.addEventListener("keydown", (e) => {
    if ((e.key === "Enter" && (e.ctrlKey || e.metaKey)) || (e.key === "Enter" && e.target === title)) {
      e.preventDefault();
      save();
    }
  });
  return modal;
}

export async function deleteTaskFlow(task) {
  const ok = await confirmDialog({ title: "Delete this task?", message: `“${task.title}” will be permanently removed.`, confirmText: "Delete", danger: true });
  if (!ok) return false;
  const done = await attempt(() => api.deleteTask(task.id), "Task deleted");
  if (done) refreshView();
  return Boolean(done);
}

export async function toggleComplete(task) {
  const next = task.status === "completed" ? "todo" : "completed";
  const r = await attempt(() => api.setTaskStatus(task.id, next));
  if (r) {
    if (next === "completed") toast(`Completed “${task.title}”`);
    refreshView();
  }
  return r;
}

/** Read-only detail dialog with quick actions. */
export function openTaskDetail(task) {
  const row = (k, ...v) => [h("dt", null, k), h("dd", null, ...v)];
  const open = isOpen(task);
  const modal = openModal({
    title: "Task",
    className: "task-detail",
    body: h("div", null,
      h("div", { class: "detail-title selectable" }, task.title),
      h("dl", { class: "detail-meta" },
        row("Status", statusBadge(task.status)),
        row("Priority", priorityBadge(task.priority)),
        row("Due", task.due_date ? `${formatDate(task.due_date)}` : h("span", { class: "faint" }, "No due date")),
        row("Project", task.project_name ? h("span", { class: "chip" }, h("span", { class: "dot", style: { "--c": task.project_color } }), h("span", null, task.project_name)) : h("span", { class: "faint" }, "None")),
        row("Category", task.category_name ? chip(task.category_name, task.category_color) : h("span", { class: "faint" }, "None")),
        row("Tags", task.tags.length ? task.tags.map((t) => h("span", { class: "chip tinted", style: { "--c": t.color } }, `#${t.name}`)) : h("span", { class: "faint" }, "None")),
        row("Created", formatTimestamp(task.created_at)),
        row("Updated", formatTimestamp(task.updated_at)),
        task.completed_at ? row("Completed", formatTimestamp(task.completed_at)) : null,
      ),
      task.description ? h("div", { class: "detail-desc selectable" }, task.description) : null,
    ),
    footer: [
      h("button", { class: "btn btn-danger", type: "button", onclick: async () => { if (await deleteTaskFlow(task)) modal.close(); } }, icon("trash", 15), "Delete"),
      h("span", { class: "spacer" }),
      h("button", { class: "btn", type: "button", onclick: () => { modal.close(); openTaskForm({ task }); } }, icon("edit", 15), "Edit"),
      h("button", { class: "btn btn-primary", type: "button", onclick: async () => { if (await toggleComplete(task)) modal.close(); } }, icon("check", 15), open ? "Mark complete" : "Reopen"),
    ],
  });
  return modal;
}
