#[derive(Debug, Clone, serde::Serialize)]
pub struct PackageInfo {
    pub name: String,
    pub version: String,
    pub installed_size_kb: u64,
    pub summary: String,
    pub desktop_name: String,
    pub source: String, // "deb" | "snap"
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct PackageDetails {
    pub name: String,
    pub version: String,
    pub architecture: String,
    pub installed_size_kb: u64,
    pub section: String,
    pub priority: String,
    pub homepage: String,
    pub depends: Vec<String>,
    pub pre_depends: Vec<String>,
    pub recommends: Vec<String>,
    pub description: String,
    pub reverse_depends: Vec<String>,
    pub source: String, // "deb" | "snap"
    // Snap-specific fields
    pub publisher: String,
    pub tracking: String,
    pub confinement: String,
    pub store_url: String,
    pub snap_id: String,
}
