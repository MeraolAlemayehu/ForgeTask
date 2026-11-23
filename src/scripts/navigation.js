// Hash-based router and sidebar.
import { h, clear, loadingBlock, errorBox } from "./ui.js";
import { icon } from "./icons.js";
import { store, onStoreChange } from "./state.js";

const routes = new Map(); // id -> { id, title, icon, render }
let current = { id: null, params: [] };
let cleanup = null;
let renderToken = 0;
let mainEl;

export function registerRoute(route) {
  routes.set(route.id, route);
}

export const navigate = (path) => {
  const target = `#/${path}`;
  if (location.hash === target) renderCurrent();
  else location.hash = target;
};
export const currentRoute = () => current;

function parse() {
  const [id, ...params] = (location.hash.replace(/^#\/?/, "") || "dashboard").split("/");
  return routes.has(id) ? { id, params } : { id: "dashboard", params: [] };
}

export async function renderCurrent({ keepScroll = false } = {}) {
  const token = ++renderToken;
  const { id, params } = (current = parse());
  const route = routes.get(id);
  const scroll = keepScroll ? mainEl.scrollTop : 0;
  if (cleanup) {
    try { cleanup(); } catch { /* ignore */ }
    cleanup = null;
  }
  paintNav();
  const page = h("div", { class: `page ${route.full ? "full" : ""}` });
  if (!keepScroll) {
    clear(mainEl).append(page);
    page.append(loadingBlock());
  }
  const staging = keepScroll ? h("div", { class: `page ${route.full ? "full" : ""}`, style: { animation: "none" } }) : page;
  try {
    if (!keepScroll) clear(staging);
    const result = await route.render(staging, params);
    if (token !== renderToken) return;
    cleanup = typeof result === "function" ? result : null;
  } catch (e) {
    if (token !== renderToken) return;
    clear(staging).append(errorBox(e));
  }
  if (keepScroll) {
    clear(mainEl).append(staging);
    mainEl.scrollTop = scroll;
  }
  document.title = `${route.title} · ForgeTask`;
}

// ---------- Sidebar ----------
const NAV = [
  { id: "dashboard", label: "Dashboard", icon: "dashboard" },
  { id: "today", label: "Today", icon: "today", badge: true },
  { id: "upcoming", label: "Upcoming", icon: "upcoming" },
  { id: "tasks", label: "My Tasks", icon: "tasks" },
  { id: "calendar", label: "Calendar", icon: "calendar" },
  { id: "kanban", label: "Kanban Board", icon: "kanban" },
  { id: "projects", label: "Projects", icon: "projects" },
  { id: "analytics", label: "Analytics", icon: "analytics" },
  { id: "labels", label: "Categories & Tags", icon: "labels" },
];

let onNewProject = () => {};
export function setNewProjectHandler(fn) { onNewProject = fn; }

function navItem(item, active) {
  const badge = item.badge && (store.todayCounts.overdue || store.todayCounts.remaining)
    ? h("span", { class: `count ${store.todayCounts.overdue ? "alert" : ""}`, title: store.todayCounts.overdue ? `${store.todayCounts.overdue} overdue` : "Tasks left today" }, store.todayCounts.overdue || store.todayCounts.remaining)
    : null;
  return h("a", { class: `nav-item ${active ? "active" : ""}`, href: `#/${item.id}`, "aria-current": active ? "page" : null }, icon(item.icon, 18), h("span", null, item.label), badge);
}

export function paintNav() {
  const nav = document.getElementById("nav");
  const foot = document.getElementById("sidebar-foot");
  if (!nav) return;
  const activeProject = current.id === "projects" ? current.params[0] : null;
  clear(nav);
  NAV.forEach((item) => nav.append(navItem(item, current.id === item.id && !activeProject)));
  const projects = store.projects.filter((p) => p.status === "active" || p.status === "on_hold");
  nav.append(h("div", { class: "nav-section" }, h("span", null, "Projects"), h("button", { type: "button", "aria-label": "New project", title: "New project", onclick: () => onNewProject() }, icon("plus", 14))));
  projects.forEach((p) =>
    nav.append(h("a", { class: `nav-item nav-project ${activeProject === p.id ? "active" : ""}`, href: `#/projects/${p.id}`, title: p.name },
      h("span", { class: "dot", style: { background: p.color } }), h("span", { class: "label" }, p.name))));
  if (!projects.length) nav.append(h("div", { class: "faint", style: { padding: "4px 10px", fontSize: "12.5px" } }, "No active projects"));
  clear(foot).append(navItem({ id: "settings", label: "Settings", icon: "settings" }, current.id === "settings"));
}

export function initRouter(main) {
  mainEl = main;
  window.addEventListener("hashchange", () => renderCurrent());
  onStoreChange(paintNav);
}
