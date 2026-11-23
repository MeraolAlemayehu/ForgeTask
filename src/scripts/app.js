import { api, inDesktopApp } from "./tauri-api.js";
import { h, toast, hasOpenModal, closeTopModal, errorMessage, errorBox, clear } from "./ui.js";
import { icon } from "./icons.js";
import { loadReference, loadToday } from "./state.js";
import { registerRoute, initRouter, renderCurrent, navigate, paintNav, setNewProjectHandler } from "./navigation.js";
import { openTaskForm } from "./task-form.js";
import { openSearch } from "./search.js";
import * as dashboard from "./dashboard.js";
import * as today from "./today.js";
import * as upcoming from "./upcoming.js";
import * as tasks from "./tasks.js";
import * as calendar from "./calendar.js";
import * as kanban from "./kanban.js";
import * as projects from "./projects.js";
import * as analytics from "./analytics.js";
import * as labels from "./labels.js";
import * as settings from "./settings.js";

[dashboard, today, upcoming, tasks, calendar, kanban, projects, analytics, labels, settings].forEach((m) => registerRoute(m.route));

async function reloadAndRender({ keepScroll = true } = {}) {
  try {
    await Promise.all([loadReference(), loadToday()]);
  } catch (e) {
    toast(errorMessage(e), "error");
  }
  await renderCurrent({ keepScroll });
}

// Views and dialogs request a refresh after changing data.
document.addEventListener("forgetask:refresh", () => reloadAndRender());

// ---------- Keyboard shortcuts ----------
const GO = { 1: "dashboard", 2: "tasks", 3: "calendar", 4: "kanban", 5: "projects", 6: "analytics" };
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape") {
    if (closeTopModal()) e.preventDefault();
    return;
  }
  if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey) return;
  const key = e.key.toLowerCase();
  if (key === "n") { e.preventDefault(); if (!hasOpenModal()) openTaskForm(); }
  else if (key === "k") { e.preventDefault(); if (!hasOpenModal()) openSearch(); }
  else if (key === ",") { e.preventDefault(); if (!hasOpenModal()) navigate("settings"); }
  else if (GO[key]) { e.preventDefault(); if (!hasOpenModal()) navigate(GO[key]); }
});
// Block the browser context menu / reload shortcuts in production builds.
document.addEventListener("contextmenu", (e) => { if (!/^(INPUT|TEXTAREA)$/.test(e.target.tagName)) e.preventDefault(); });

// ---------- Boot ----------
async function boot() {
  const main = document.getElementById("main");
  document.getElementById("search-icon").append(icon("search", 15));
  document.getElementById("open-search").addEventListener("click", () => openSearch());
  document.getElementById("new-task").addEventListener("click", () => openTaskForm());
  setNewProjectHandler(() => projects.openProjectForm());
  initRouter(main);

  if (!inDesktopApp) {
    main.append(h("div", { class: "page" }, errorBox({ message: "ForgeTask must run inside its desktop window. Start it with `npm run tauri dev`, or install the packaged app." })));
    return;
  }
  try {
    await Promise.all([loadReference(), loadToday()]);
  } catch (e) {
    clear(main).append(h("div", { class: "page" }, errorBox(e)));
    return;
  }
  paintNav();
  await renderCurrent();
  // Keep "today" fresh when the app stays open overnight or regains focus.
  let lastDay = new Date().toDateString();
  window.addEventListener("focus", () => {
    if (new Date().toDateString() !== lastDay) { lastDay = new Date().toDateString(); reloadAndRender(); }
    else loadToday();
  });
}
boot();
