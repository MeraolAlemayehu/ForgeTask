import { api } from "./tauri-api.js";
import { h, clear, openModal, attempt, confirmDialog, field, colorPicker, emptyState, plural, PALETTE } from "./ui.js";
import { icon } from "./icons.js";
import { refreshView } from "./state.js";
import { pageHead, cardHead } from "./components.js";

function editDialog(kind, item, ops) {
  const name = h("input", { class: "input", value: item.name, maxLength: 40, autofocus: true, "aria-label": `${kind} name` });
  const color = colorPicker(item.color);
  const save = async () => {
    if (!name.value.trim()) { name.classList.add("invalid"); name.focus(); return; }
    const r = await attempt(() => ops.update(item.id, { name: name.value, color: color.value }), `${kind} saved`);
    if (r) { m.close(); refreshView(); }
  };
  const m = openModal({
    title: `Edit ${kind.toLowerCase()}`, size: "narrow",
    body: h("div", { class: "stack", style: { gap: "14px" } }, field("Name", name), h("div", { class: "field" }, h("label", null, "Color"), color.el)),
    footer: [h("span", { class: "spacer" }), h("button", { class: "btn", type: "button", onclick: () => m.close() }, "Cancel"), h("button", { class: "btn btn-primary", type: "button", onclick: save }, "Save")],
  });
  name.addEventListener("keydown", (e) => e.key === "Enter" && save());
}

function panel({ kind, plural: pluralName, items, ops, blurb, prefix = "" }) {
  const name = h("input", { class: "input", placeholder: `New ${kind.toLowerCase()} name`, maxLength: 40, "aria-label": `New ${kind.toLowerCase()} name` });
  let color = PALETTE[kind === "Tag" ? 0 : 1];
  const colorInput = h("input", { type: "color", value: color.toLowerCase(), "aria-label": "Color" });
  colorInput.addEventListener("input", () => (color = colorInput.value));
  const add = async () => {
    if (!name.value.trim()) { name.focus(); return; }
    const r = await attempt(() => ops.create({ name: name.value, color }), `${kind} added`);
    if (r) { name.value = ""; refreshView(); }
  };
  name.addEventListener("keydown", (e) => e.key === "Enter" && add());

  const list = items.length
    ? h("div", null, items.map((it) => h("div", { class: "label-row" },
      h("span", { class: "sw", style: { "--c": it.color } }), h("span", { class: "nm", title: it.name }, `${prefix}${it.name}`), h("span", { class: "ct" }, plural(it.task_count, "task")),
      h("div", { class: "btns" },
        h("button", { class: "btn btn-icon", type: "button", "aria-label": `Edit ${it.name}`, onclick: () => editDialog(kind, it, ops) }, icon("edit", 15)),
        h("button", { class: "btn btn-icon danger", type: "button", "aria-label": `Delete ${it.name}`, onclick: async () => {
          const ok = await confirmDialog({ title: `Delete ${kind.toLowerCase()}?`, message: it.task_count ? `“${it.name}” is used by ${plural(it.task_count, "task")}. The tasks stay; they just lose this ${kind.toLowerCase()}.` : `“${it.name}” will be removed.`, confirmText: "Delete", danger: true });
          if (ok && (await attempt(() => ops.remove(it.id), `${kind} deleted`))) refreshView();
        } }, icon("trash", 15))))))
    : emptyState({ compact: true, iconName: "labels", title: `No ${pluralName.toLowerCase()} yet`, text: blurb });

  return h("div", { class: "card" }, cardHead(pluralName, h("span", { class: "hint" }, items.length)),
    h("div", { class: "label-add" }, name, colorInput, h("button", { class: "btn btn-primary", type: "button", onclick: add }, icon("plus", 15), "Add")), list);
}

export async function render(container) {
  const [categories, tags] = await Promise.all([api.listCategories(), api.listTags()]);
  container.append(
    pageHead({ title: "Categories & Tags", subtitle: "Organise tasks beyond projects. Each task has one category and any number of tags." }),
    h("div", { class: "grid cols-2" },
      panel({ kind: "Category", plural: "Categories", items: categories, blurb: "Broad areas of life or work, like Work, Health or Finance.", ops: { create: api.createCategory, update: api.updateCategory, remove: api.deleteCategory } }),
      panel({ kind: "Tag", plural: "Tags", items: tags, prefix: "#", blurb: "Flexible labels such as quick win or waiting.", ops: { create: api.createTag, update: api.updateTag, remove: api.deleteTag } })));
}

export const route = { id: "labels", title: "Categories & Tags", render };
