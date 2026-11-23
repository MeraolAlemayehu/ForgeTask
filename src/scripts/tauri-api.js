// The only bridge to the Rust backend. All data access goes through Tauri IPC commands;
// JavaScript never touches SQLite directly.

const tauri = window.__TAURI__;
export const inDesktopApp = Boolean(tauri && tauri.core && tauri.core.invoke);

export class ApiError extends Error {
  constructor(code, message) {
    super(message);
    this.code = code;
  }
}

function toApiError(e) {
  if (e && typeof e === "object" && "message" in e) return new ApiError(e.code || "error", e.message);
  return new ApiError("error", String(e));
}

async function call(command, args = {}) {
  if (!inDesktopApp) {
    throw new ApiError("no_backend", "ForgeTask needs its desktop shell to run. Launch it with `npm run tauri dev` or install the app.");
  }
  try {
    return await tauri.core.invoke(command, args);
  } catch (e) {
    throw toApiError(e);
  }
}

export const api = {
  // tasks
  listTasks: (filter = {}) => call("list_tasks", { filter }),
  getTask: (id) => call("get_task", { id }),
  createTask: (input) => call("create_task", { input }),
  updateTask: (id, input) => call("update_task", { id, input }),
  deleteTask: (id) => call("delete_task", { id }),
  setTaskStatus: (id, status) => call("set_task_status", { id, status }),
  moveTask: (id, status, position) => call("move_task", { id, status, position }),
  getToday: () => call("get_today"),
  // projects
  listProjects: () => call("list_projects"),
  getProject: (id) => call("get_project", { id }),
  createProject: (input) => call("create_project", { input }),
  updateProject: (id, input) => call("update_project", { id, input }),
  deleteProject: (id) => call("delete_project", { id }),
  // categories and tags
  listCategories: () => call("list_categories"),
  createCategory: (input) => call("create_category", { input }),
  updateCategory: (id, input) => call("update_category", { id, input }),
  deleteCategory: (id) => call("delete_category", { id }),
  listTags: () => call("list_tags"),
  createTag: (input) => call("create_tag", { input }),
  updateTag: (id, input) => call("update_tag", { id, input }),
  deleteTag: (id) => call("delete_tag", { id }),
  // insights
  getDashboard: () => call("get_dashboard"),
  getAnalytics: () => call("get_analytics"),
  listActivity: (limit = 50) => call("list_activity", { limit }),
  // system
  getSettings: () => call("get_settings"),
  updateSettings: (values) => call("update_settings", { values }),
  getAppInfo: () => call("get_app_info"),
  exportData: () => call("export_data_to_file"),
  importData: (mode) => call("import_data_from_file", { mode }),
  seedDemoData: () => call("seed_demo_data"),
  clearAllData: () => call("clear_all_data"),
  sendTestNotification: () => call("send_test_notification"),
};
