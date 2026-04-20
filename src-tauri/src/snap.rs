use crate::package::{PackageDetails, PackageInfo};
use std::process::Command;

/// List all installed snap packages.
/// Returns an empty Vec if the `snap` command is not available.
pub fn list_snap_packages() -> Vec<PackageInfo> {
    let output = match Command::new("snap").arg("list").output() {
        Ok(o) => o,
        Err(_) => return Vec::new(), // snap not installed — silent
    };

    if !output.status.success() {
        return Vec::new();
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut packages = Vec::new();

    for (i, line) in stdout.lines().enumerate() {
        // Skip header line
        if i == 0 {
            continue;
        }

        let cols: Vec<&str> = line.split_whitespace().collect();
        // Expected: Name Version Rev Tracking Publisher Notes
        if cols.len() < 4 {
            continue;
        }

        packages.push(PackageInfo {
            name: cols[0].to_string(),
            version: cols[1].to_string(),
            installed_size_kb: 0, // snap list doesn't provide size
            summary: String::new(),
            desktop_name: String::new(),
            source: "snap".to_string(),
        });
    }

    packages.sort_by(|a, b| a.name.cmp(&b.name));
    packages
}

/// Get detailed information about a snap package.
pub fn get_snap_details(name: &str) -> Result<PackageDetails, String> {
    let output = Command::new("snap")
        .args(["info", name])
        .output()
        .map_err(|e| format!("Failed to execute snap info: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "snap info failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    parse_snap_info(&stdout, name)
}

fn parse_snap_info(text: &str, name: &str) -> Result<PackageDetails, String> {
    let mut details = PackageDetails {
        name: name.to_string(),
        version: String::new(),
        architecture: String::new(),
        installed_size_kb: 0,
        section: String::new(),
        priority: String::new(),
        homepage: String::new(),
        depends: Vec::new(),
        pre_depends: Vec::new(),
        recommends: Vec::new(),
        description: String::new(),
        reverse_depends: Vec::new(),
        source: "snap".to_string(),
        publisher: String::new(),
        tracking: String::new(),
        confinement: String::new(),
        store_url: String::new(),
        snap_id: String::new(),
    };

    let mut in_description = false;
    let mut description_lines: Vec<String> = Vec::new();

    for line in text.lines() {
        // Description is a multi-line block starting with "description: |"
        if in_description {
            if line.starts_with("  ") || line.starts_with('\t') {
                description_lines.push(line.trim().to_string());
                continue;
            } else if line.trim().is_empty() {
                description_lines.push(String::new());
                continue;
            } else {
                in_description = false;
                // fall through to parse this line as key-value
            }
        }

        if let Some((key, value)) = line.split_once(':') {
            let key = key.trim();
            let value = value.trim();

            match key {
                "name" => details.name = value.to_string(),
                "summary" => details.description = value.to_string(),
                "version" => details.version = value.to_string(),
                "publisher" => {
                    // Publisher field may contain unicode stars, e.g. "Canonical✓"
                    details.publisher = value.to_string();
                }
                "tracking" => details.tracking = value.to_string(),
                "confinement" => details.confinement = value.to_string(),
                "store-url" => {
                    // Rejoin in case URL was split on ':'
                    let full_value = line.splitn(2, ':').nth(1).unwrap_or("").trim();
                    details.store_url = full_value.to_string();
                }
                "snap-id" => details.snap_id = value.to_string(),
                "installed" => {
                    // Format: "123MB (rev 456) ..." — parse the size
                    details.installed_size_kb = parse_snap_size(value);
                }
                "description" => {
                    if value == "|" || value.is_empty() {
                        in_description = true;
                    } else {
                        details.description = value.to_string();
                    }
                }
                _ => {}
            }
        }
    }

    if !description_lines.is_empty() {
        details.description = description_lines.join("\n");
    }

    Ok(details)
}

/// Parse snap size string like "123MB" or "1.2GB" into KB
fn parse_snap_size(installed_field: &str) -> u64 {
    // The installed field looks like: "281MB (rev 123)"
    let size_part = installed_field.split_whitespace().next().unwrap_or("");

    if let Some(mb_str) = size_part.strip_suffix("MB") {
        mb_str.parse::<f64>().map(|v| (v * 1024.0) as u64).unwrap_or(0)
    } else if let Some(gb_str) = size_part.strip_suffix("GB") {
        gb_str.parse::<f64>().map(|v| (v * 1024.0 * 1024.0) as u64).unwrap_or(0)
    } else if let Some(kb_str) = size_part.strip_suffix("kB") {
        kb_str.parse::<u64>().unwrap_or(0)
    } else {
        0
    }
}

/// Remove a snap package using pkexec, streaming output as Tauri events.
pub fn remove_snap(name: &str, app: &tauri::AppHandle) -> Result<String, String> {
    use std::io::{BufRead, BufReader};
    use std::sync::mpsc;
    use std::thread;
    use tauri::Emitter;

    let mut child = Command::new("pkexec")
        .args(["snap", "remove", name])
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to execute pkexec snap remove: {}", e))?;

    let stdout = child.stdout.take().expect("stdout pipe missing");
    let stderr = child.stderr.take().expect("stderr pipe missing");

    let (tx, rx) = mpsc::channel::<String>();
    let tx2 = tx.clone();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines().flatten() {
            if tx.send(line).is_err() { break; }
        }
    });
    thread::spawn(move || {
        for line in BufReader::new(stderr).lines().flatten() {
            if tx2.send(line).is_err() { break; }
        }
    });

    for line in rx {
        let _ = app.emit("uninstall-progress", &line);
    }

    let status = child.wait().map_err(|e| format!("Process wait failed: {}", e))?;

    if status.success() {
        Ok(format!("Successfully removed snap '{}'", name))
    } else {
        let code = status.code().unwrap_or(-1);
        if code == 126 {
            return Err("Authentication cancelled by user".to_string());
        }
        Err(format!("Snap remove failed (exit {})", code))
    }
}
