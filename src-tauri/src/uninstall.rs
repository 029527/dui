use std::io::{BufRead, BufReader};
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use tauri::Emitter;

pub fn run_uninstall(name: &str, mode: &str, app: &tauri::AppHandle) -> Result<String, String> {
    let (program, args): (&str, Vec<&str>) = match mode {
        "remove" => ("pkexec", vec!["dpkg", "--remove", name]),
        "purge" => ("pkexec", vec!["dpkg", "--purge", name]),
        "purge_autoremove" => (
            "pkexec",
            vec!["apt-get", "purge", "--autoremove", "-y", name],
        ),
        _ => return Err(format!("Unknown uninstall mode: {}", mode)),
    };

    let mut child = Command::new(program)
        .args(&args)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|e| format!("Failed to execute {}: {}", program, e))?;

    let stdout = child.stdout.take().expect("stdout pipe missing");
    let stderr = child.stderr.take().expect("stderr pipe missing");

    // Read stdout and stderr concurrently to avoid pipe buffer deadlocks.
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

    let mut all_output = String::new();
    for line in rx {
        let _ = app.emit("uninstall-progress", &line);
        all_output.push_str(&line);
        all_output.push('\n');
    }

    let status = child.wait().map_err(|e| format!("Process wait failed: {}", e))?;

    if status.success() {
        return Ok(format!("Successfully uninstalled '{}'", name));
    }

    let code = status.code().unwrap_or(-1);
    if code == 126 {
        return Err("Authentication cancelled by user".to_string());
    }

    // If the target package was actually removed despite non-zero exit,
    // the failure is dpkg configuring *other* packages (pre-existing system issue).
    if was_package_removed(name, &all_output) {
        return Ok(format!(
            "Warning: '{}' was removed, but dpkg failed to configure other packages. Run: sudo dpkg --configure -a",
            name
        ));
    }

    Err(format!("Uninstall failed (exit {})", code))
}

/// Check if the target package's removal step appeared in dpkg/apt output.
fn was_package_removed(name: &str, combined: &str) -> bool {
    // dpkg English: "Removing pkgname (version)"
    // dpkg Chinese: "正在卸载 pkgname (version)"
    // purge Chinese: "正在清除 pkgname (version)"
    [
        format!("Removing {} (", name),
        format!("Purging {} (", name),
        format!("正在卸载 {} (", name),
        format!("正在清除 {} (", name),
    ]
    .iter()
    .any(|p| combined.contains(p.as_str()))
}
