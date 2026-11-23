//! ForgeTask backend library. The desktop entry point is `run()`.

pub mod commands;
pub mod database;
pub mod errors;
pub mod models;
pub mod repositories;
pub mod services;
pub mod utils;

use tauri::Manager;
use tauri_plugin_autostart::MacosLauncher;

use commands::*;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .setup(|app| {
            let dir = database::resolve_data_dir(app.path().app_data_dir()?);
            let db_path = dir.join(database::DB_FILE_NAME);
            let pool = tauri::async_runtime::block_on(database::connect(&db_path))?;

            // FORGETASK_DEMO=1 loads sample data into an empty workspace (development aid).
            if std::env::var_os("FORGETASK_DEMO").is_some() {
                let _ = tauri::async_runtime::block_on(services::demo_service::seed(
                    &pool,
                    utils::dates::today_local(),
                ));
            }

            notify::spawn_scheduler(app.handle().clone(), pool.clone());
            app.manage(AppState { pool, db_path });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            tasks::list_tasks,
            tasks::get_task,
            tasks::create_task,
            tasks::update_task,
            tasks::delete_task,
            tasks::set_task_status,
            tasks::move_task,
            tasks::get_today,
            projects::list_projects,
            projects::get_project,
            projects::create_project,
            projects::update_project,
            projects::delete_project,
            labels::list_categories,
            labels::create_category,
            labels::update_category,
            labels::delete_category,
            labels::list_tags,
            labels::create_tag,
            labels::update_tag,
            labels::delete_tag,
            insights::get_dashboard,
            insights::get_analytics,
            insights::list_activity,
            system::get_settings,
            system::update_settings,
            system::get_app_info,
            system::export_data_to_file,
            system::import_data_from_file,
            system::seed_demo_data,
            system::clear_all_data,
            system::send_test_notification,
        ])
        .run(tauri::generate_context!())
        .expect("error while running ForgeTask");
}
