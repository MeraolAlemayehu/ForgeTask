// Reference data (projects, categories, tags, settings) cached for dropdowns and the sidebar.
import { api } from "./tauri-api.js";
import { setDateFormat } from "./dates.js";

export const store = {
  projects: [],
  categories: [],
  tags: [],
  settings: {},
  todayCounts: { overdue: 0, remaining: 0 },
};

const listeners = new Set();
export const onStoreChange = (fn) => (listeners.add(fn), () => listeners.delete(fn));
const notify = () => listeners.forEach((fn) => fn());

export async function loadReference() {
  const [projects, categories, tags, settings] = await Promise.all([api.listProjects(), api.listCategories(), api.listTags(), api.getSettings()]);
  Object.assign(store, { projects, categories, tags, settings });
  applyAppearance();
  notify();
}

export async function loadToday() {
  try {
    const t = await api.getToday();
    store.todayCounts = { overdue: t.overdue.length, remaining: t.remaining };
    notify();
  } catch {
    /* sidebar badge is best-effort */
  }
}

const media = window.matchMedia ? window.matchMedia("(prefers-color-scheme: dark)") : null;
export function applyAppearance() {
  const s = store.settings;
  const theme = s.theme === "system" ? (media && !media.matches ? "light" : "dark") : s.theme || "dark";
  document.documentElement.dataset.theme = theme;
  document.documentElement.dataset.accent = s.accent || "violet";
  setDateFormat(s.date_format);
}
if (media && media.addEventListener) media.addEventListener("change", () => store.settings.theme === "system" && applyAppearance());

export const getProject = (id) => store.projects.find((p) => p.id === id);
export const activeProjects = () => store.projects.filter((p) => p.status === "active" || p.status === "on_hold");

/** Ask the shell to reload reference data and re-render the current view after a change. */
export const refreshView = () => document.dispatchEvent(new CustomEvent("forgetask:refresh"));
