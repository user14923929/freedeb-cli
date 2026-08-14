use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::io::Write;
use std::path::Path;

/// Base URL of the freedeb index server. Override with FREEDEB_SERVER env var.
fn server_url() -> String {
    std::env::var("FREEDEB_SERVER").unwrap_or_else(|_| "https://freedeb.example.org".to_string())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PackageEntry {
    pub name: String,
    pub version: String,
    pub arch: String,
    pub deb_url: String,
    pub sha256: String,
}

pub fn fetch_index() -> Result<Vec<PackageEntry>> {
    let url = format!("{}/api/index", server_url());
    let resp: Vec<PackageEntry> = reqwest::blocking::get(&url)
        .context("failed to reach freedeb server")?
        .json()
        .context("failed to parse index response")?;
    Ok(resp)
}

pub fn fetch_package_info(name: &str) -> Result<PackageEntry> {
    let url = format!("{}/api/package/{}", server_url(), name);
    let resp = reqwest::blocking::get(&url).context("failed to reach freedeb server")?;
    if !resp.status().is_success() {
        anyhow::bail!("server returned {}", resp.status());
    }
    Ok(resp.json()?)
}

pub fn download_file(url: &str, dest: &Path) -> Result<()> {
    let mut resp = reqwest::blocking::get(url).context("download failed")?;
    if !resp.status().is_success() {
        anyhow::bail!("download failed with status {}", resp.status());
    }
    let mut file = std::fs::File::create(dest)?;
    let mut buf = Vec::new();
    resp.copy_to(&mut buf)?;
    file.write_all(&buf)?;
    Ok(())
}