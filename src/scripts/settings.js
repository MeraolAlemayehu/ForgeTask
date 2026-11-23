import { api } from "./tauri-api.js";
import { h, clear, toast, attempt, confirmDialog, openModal, plural } from "./ui.js";
import { icon } from "./icons.js";
import { store, applyAppearance, refreshView } from "./state.js";
import { pageHead, cardHead } from "./components.js";
import { PRIORITIES } from "./badges.js";

const bytes = (n) => (n < 1024 ? `${n} B` : n < 1048576 ? `${(n / 1024).toFixed(1)} KB` : `${(n / 1048576).toFixed(1)} MB`);

async function save(patch, message = "Settings saved") {
  const r = await attempt(() => api.updateSettings(patch));
  if (r && typeof r === "object") {
    store.settings = r;
    applyAppearance();
    toast(message);
    return true;
  }
  return false;
}

function row(label, hint, control) {
  return h("div", { class: "set-row" }, h("div", { class: "lbl" }, h("b", null, label), hint ? h("span", null, hint) : null), h("div", { class: "ctl" }, control));
}

function select(key, options) {
  const el = h("select", { class: "select", "aria-label": key }, options.map(([v, l]) => h("option", { value: v, selected: store.settings[key] === v }, l)));
  el.addEventListener("change", async () => { if (!(await save({ [key]: el.value }))) el.value = store.settings[key]; else if (["date_format", "week_start", "theme", "accent"].includes(key)) refreshView(); });
  return el;
}

function toggle(key, onSaved) {
  const input = h("input", { type: "checkbox", checked: store.settings[key] === "true", "aria-label": key });
  input.addEventListener("change", async () => {
    const ok = await save({ [key]: String(input.checked) });
    if (!ok) input.checked = !input.checked; else onSaved && onSaved(input.checked);
  });
  return h("label", { class: "switch" }, input, h("span"));
}

export async function render(container) {
  const info = await api.getAppInfo();
  const s = store.settings;

  const nameInput = h("input", { class: "input", value: s.display_name || "", maxLength: 40, placeholder: "Your name", "aria-label": "Display name" });
  nameInput.addEventListener("change", () => save({ display_name: nameInput.value }));

  const themeCards = h("div", { class: "theme-cards" }, [["dark", "Dark"], ["light", "Light"], ["system", "System"]].map(([id, label]) =>
    h("button", { type: "button", class: `theme-card ${s.theme === id ? "on" : ""}`, "aria-pressed": String(s.theme === id), onclick: async () => { if (await save({ theme: id })) refreshView(); } }, h("div", { class: `prev ${id}` }, h("i"), h("i")), label)));
  const accents = h("div", { class: "accent-dots" }, [["violet", "#8B7CFF"], ["teal", "#42D9C8"]].map(([id, c]) =>
    h("button", { type: "button", class: s.accent === id ? "on" : "", style: { "--c": c }, "aria-label": `${id} accent`, "aria-pressed": String(s.accent === id), onclick: async () => { if (await save({ accent: id })) refreshView(); } })));

  const importDlg = async (mode) => {
    if (mode === "replace") {
      const ok = await confirmDialog({ title: "Replace all data?", message: "Everything currently in ForgeTask will be deleted and replaced by the contents of the backup file. This cannot be undone. Export a backup first if unsure.", confirmText: "Choose file…", danger: true });
      if (!ok) return;
    }
    const r = await attempt(() => api.importData(mode));
    if (r && r !== true) {
      toast(`Imported ${plural(r.tasks, "task")}, ${plural(r.projects, "project")}, ${plural(r.categories, "category", "categories")} and ${plural(r.tags, "tag")}`);
      refreshView();
    }
  };

  container.append(
    pageHead({ title: "Settings", subtitle: "Preferences are stored locally on this computer." }),
    h("div", { class: "settings-wrap" },
      h("div", { class: "card set-section" }, cardHead("Appearance"),
        row("Theme", "ForgeTask is designed dark-first.", themeCards),
        row("Accent color", null, accents),
        row("Your name", "Used in the dashboard greeting.", nameInput)),

      h("div", { class: "card set-section" }, cardHead("Tasks and dates"),
        row("Default priority", "Applied to new tasks unless you choose another.", select("default_priority", PRIORITIES.map((p) => [p.id, p.label]))),
        row("Date format", "How dates are displayed.", select("date_format", [["mdy", "Mar 18, 2026"], ["dmy", "18 Mar 2026"], ["ymd", "2026-03-18"]])),
        row("Week starts on", "Used by the calendar.", select("week_start", [["monday", "Monday"], ["sunday", "Sunday"]]))),

      h("div", { class: "card set-section" }, cardHead("Notifications and start-up"),
        row("Deadline notifications", "A daily summary of overdue and upcoming tasks, shown as a native notification.", toggle("notifications_enabled")),
        row("Look ahead", "Include tasks due within this many days.", select("notify_days_before", [["0", "Only today and overdue"], ["1", "Tomorrow"], ["2", "2 days"], ["3", "3 days"], ["7", "A week"]])),
        row("Test notification", "Check that Windows lets ForgeTask show notifications.", h("button", { class: "btn", type: "button", onclick: () => attempt(() => api.sendTestNotification(), "Notification sent") }, icon("bell", 15), "Send test")),
        row("Launch at login", "Start ForgeTask when you sign in to your computer.", toggle("launch_at_startup"))),

      h("div", { class: "card set-section" }, cardHead("Data"),
        row("Export backup", "Save everything as a JSON file.", h("button", { class: "btn", type: "button", onclick: async () => { const p = await attempt(() => api.exportData()); if (typeof p === "string") toast(`Backup saved to ${p}`); } }, icon("download", 15), "Export…")),
        row("Import backup", "Merge adds to your data; Replace swaps it for the file’s contents.", h("div", { style: { display: "flex", gap: "8px" } }, h("button", { class: "btn", type: "button", onclick: () => importDlg("merge") }, icon("upload", 15), "Merge…"), h("button", { class: "btn", type: "button", onclick: () => importDlg("replace") }, "Replace…"))),
        row("Sample data", "Fill an empty workspace with example projects and tasks.", h("button", { class: "btn", type: "button", onclick: async () => { if (await attempt(() => api.seedDemoData(), "Sample data loaded")) refreshView(); } }, icon("spark", 15), "Load sample data"))),

      h("div", { class: "card set-section danger-zone" }, cardHead("Danger zone"),
        row("Delete all data", "Permanently removes every task, project, category, tag and setting.", h("button", { class: "btn btn-danger", type: "button", onclick: async () => {
          if (await confirmDialog({ title: "Delete everything?", message: "This permanently deletes all of your tasks, projects, categories, tags and settings. Export a backup first if you might need them.", confirmText: "Delete everything", danger: true }) && (await attempt(() => api.clearAllData(), "All data deleted"))) refreshView();
        } }, icon("trash", 15), "Delete all data"))),

      h("div", { class: "card set-section" }, cardHead("About ForgeTask"),
        h("dl", { class: "kv selectable" },
          h("dt", null, "Version"), h("dd", null, info.version),
          h("dt", null, "Platform"), h("dd", null, info.platform),
          h("dt", null, "Database file"), h("dd", null, info.database_path),
          h("dt", null, "Database size"), h("dd", null, bytes(info.database_size_bytes)),
          h("dt", null, "Contents"), h("dd", null, `${plural(info.tasks, "task")} · ${plural(info.projects, "project")} · ${plural(info.categories, "category", "categories")} · ${plural(info.tags, "tag")}`)),
        h("p", { class: "faint", style: { marginTop: "14px", fontSize: "12.5px" } }, "Shortcuts: Ctrl+N new task · Ctrl+K search · Ctrl+1 Dashboard · Ctrl+2 My Tasks · Ctrl+3 Calendar · Ctrl+4 Kanban · Ctrl+5 Projects · Ctrl+6 Analytics · Ctrl+, Settings · Esc closes dialogs."))));
}

export const route = { id: "settings", title: "Settings", render };
