export type PackageSource = "deb" | "snap";

export interface PackageInfo {
  name: string;
  version: string;
  installed_size_kb: number;
  summary: string;
  desktop_name: string;
  source: PackageSource;
}

export interface PackageDetails {
  name: string;
  version: string;
  architecture: string;
  installed_size_kb: number;
  section: string;
  priority: string;
  homepage: string;
  depends: string[];
  pre_depends: string[];
  recommends: string[];
  description: string;
  reverse_depends: string[];
  source: PackageSource;
  publisher: string;
  tracking: string;
  confinement: string;
  store_url: string;
  snap_id: string;
}

export type UninstallMode = "remove" | "purge" | "purge_autoremove";
