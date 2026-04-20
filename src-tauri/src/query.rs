use crate::package::{PackageDetails, PackageInfo};
use std::collections::HashMap;
use std::fs;
use std::process::Command;

/// Build a mapping from package name -> desktop display names.
/// Reads /var/lib/dpkg/info/*.list files to find which package owns each
/// .desktop file, then reads the Name= field from the .desktop file itself.
/// This avoids calling `dpkg -S` with a glob, which scans the entire dpkg
/// database and can hang for seconds.
fn build_desktop_name_map() -> HashMap<String, Vec<String>> {
    let mut map: HashMap<String, Vec<String>> = HashMap::new();

    // Step 1: scan /var/lib/dpkg/info/*.list to build file_path -> pkg_name
    let info_dir = match fs::read_dir("/var/lib/dpkg/info") {
        Ok(d) => d,
        Err(_) => return map,
    };

    // Step 2: for matching .desktop entries, read the Name= field
    for entry in info_dir.flatten() {
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("list") {
            continue;
        }

        // Package name is the file stem; strip architecture suffix (e.g. "pkg:amd64" -> "pkg")
        let pkg_name = match path.file_stem().and_then(|s| s.to_str()) {
            Some(n) => n.split(':').next().unwrap_or(n).to_string(),
            None => continue,
        };

        let Ok(content) = fs::read_to_string(&path) else {
            continue;
        };

        for file_line in content.lines() {
            if file_line.starts_with("/usr/share/applications/") && file_line.ends_with(".desktop") {
                if let Ok(desktop) = fs::read_to_string(file_line) {
                    for entry in desktop.lines() {
                        if let Some(name) = entry.strip_prefix("Name=") {
                            let name = name.trim();
                            if !name.is_empty() {
                                map.entry(pkg_name.clone())
                                    .or_default()
                                    .push(name.to_string());
                            }
                            break;
                        }
                    }
                }
            }
        }
    }

    // Deduplicate
    for names in map.values_mut() {
        names.sort();
        names.dedup();
    }

    map
}

pub fn list_installed_packages() -> Result<Vec<PackageInfo>, String> {
    let output = Command::new("dpkg-query")
        .args([
            "-W",
            "--showformat",
            "${Package}\t${Version}\t${Installed-Size}\t${db:Status-Abbrev}\t${binary:Summary}\n",
        ])
        .output()
        .map_err(|e| format!("Failed to execute dpkg-query: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "dpkg-query failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let desktop_names = build_desktop_name_map();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut packages = Vec::new();

    for line in stdout.lines() {
        let parts: Vec<&str> = line.splitn(5, '\t').collect();
        if parts.len() < 5 {
            continue;
        }

        let status = parts[3].trim();
        if !status.starts_with("ii") {
            continue;
        }

        let pkg_name = parts[0].to_string();
        let installed_size_kb = parts[2].parse::<u64>().unwrap_or(0);
        let desktop_name = desktop_names
            .get(&pkg_name)
            .map(|names| names.join(", "))
            .unwrap_or_default();

        packages.push(PackageInfo {
            name: pkg_name,
            version: parts[1].to_string(),
            installed_size_kb,
            summary: parts[4].to_string(),
            desktop_name,
            source: "deb".to_string(),
        });
    }

    // Deduplicate multi-arch packages (e.g. gcc-14-base:amd64 & gcc-14-base:i386
    // both appear as "gcc-14-base"). Keep the entry with the larger installed size.
    packages.sort_by(|a, b| a.name.cmp(&b.name).then(b.installed_size_kb.cmp(&a.installed_size_kb)));
    packages.dedup_by(|a, b| a.name == b.name);
    Ok(packages)
}

pub fn get_details(name: &str) -> Result<PackageDetails, String> {
    let output = Command::new("dpkg-query")
        .args(["-s", name])
        .output()
        .map_err(|e| format!("Failed to execute dpkg-query: {}", e))?;

    if !output.status.success() {
        return Err(format!(
            "dpkg-query -s failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let details = parse_dpkg_status(&stdout, name)?;

    let reverse_depends = get_reverse_depends(name).unwrap_or_default();

    Ok(PackageDetails {
        reverse_depends,
        ..details
    })
}

fn parse_dpkg_status(text: &str, name: &str) -> Result<PackageDetails, String> {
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
        source: "deb".to_string(),
        publisher: String::new(),
        tracking: String::new(),
        confinement: String::new(),
        store_url: String::new(),
        snap_id: String::new(),
    };

    let mut in_description = false;
    let mut description_lines: Vec<String> = Vec::new();

    for line in text.lines() {
        if in_description {
            if line.starts_with(' ') || line.starts_with('\t') {
                let trimmed = line.strip_prefix(' ').unwrap_or(line);
                if trimmed == "." {
                    description_lines.push(String::new());
                } else {
                    description_lines.push(trimmed.to_string());
                }
                continue;
            } else {
                in_description = false;
            }
        }

        if let Some((key, value)) = line.split_once(": ") {
            let value = value.trim();
            match key {
                "Package" => details.name = value.to_string(),
                "Version" => details.version = value.to_string(),
                "Architecture" => details.architecture = value.to_string(),
                "Installed-Size" => {
                    details.installed_size_kb = value.parse().unwrap_or(0);
                }
                "Section" => details.section = value.to_string(),
                "Priority" => details.priority = value.to_string(),
                "Homepage" => details.homepage = value.to_string(),
                "Depends" => {
                    details.depends = parse_dep_list(value);
                }
                "Pre-Depends" => {
                    details.pre_depends = parse_dep_list(value);
                }
                "Recommends" => {
                    details.recommends = parse_dep_list(value);
                }
                "Description" => {
                    description_lines.push(value.to_string());
                    in_description = true;
                }
                _ => {}
            }
        }
    }

    details.description = description_lines.join("\n");
    Ok(details)
}

fn parse_dep_list(value: &str) -> Vec<String> {
    value
        .split(", ")
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn get_reverse_depends(name: &str) -> Result<Vec<String>, String> {
    let output = Command::new("apt-cache")
        .args(["rdepends", "--installed", name])
        .output()
        .map_err(|e| format!("Failed to execute apt-cache: {}", e))?;

    if !output.status.success() {
        return Ok(Vec::new());
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let mut deps = Vec::new();
    let mut started = false;

    for line in stdout.lines() {
        if line.starts_with("Reverse Depends:") {
            started = true;
            continue;
        }
        if started {
            let trimmed = line.trim().trim_start_matches('|').trim();
            if !trimmed.is_empty() {
                deps.push(trimmed.to_string());
            }
        }
    }

    deps.sort();
    deps.dedup();
    Ok(deps)
}
