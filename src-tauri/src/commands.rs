use crate::package::{PackageDetails, PackageInfo};
use crate::query;
use crate::snap;
use crate::uninstall;
use tauri_plugin_notification::NotificationExt;

#[tauri::command]
pub async fn list_packages() -> Result<Vec<PackageInfo>, String> {
    let (deb_result, snap_pkgs) = tokio::join!(
        tokio::task::spawn_blocking(|| query::list_installed_packages()),
        tokio::task::spawn_blocking(|| snap::list_snap_packages()),
    );

    let mut packages = deb_result
        .map_err(|e| format!("Task join error: {}", e))?
        ?;

    let snap_packages = snap_pkgs
        .map_err(|e| format!("Task join error: {}", e))?;

    packages.extend(snap_packages);
    packages.sort_by(|a, b| a.name.cmp(&b.name));

    Ok(packages)
}

#[tauri::command]
pub async fn get_package_details(name: String, source: String) -> Result<PackageDetails, String> {
    tokio::task::spawn_blocking(move || match source.as_str() {
        "snap" => snap::get_snap_details(&name),
        _ => query::get_details(&name),
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

#[tauri::command]
pub async fn uninstall_package(
    app: tauri::AppHandle,
    name: String,
    mode: String,
    source: String,
) -> Result<String, String> {
    tokio::task::spawn_blocking(move || match source.as_str() {
        "snap" => snap::remove_snap(&name, &app),
        _ => uninstall::run_uninstall(&name, &mode, &app),
    })
    .await
    .map_err(|e| format!("Task join error: {}", e))?
}

#[tauri::command]
pub async fn send_notification(
    app: tauri::AppHandle,
    title: String,
    body: String,
) -> Result<(), String> {
    app.notification()
        .builder()
        .title(&title)
        .body(&body)
        .show()
        .map_err(|e| format!("Notification error: {}", e))
}
