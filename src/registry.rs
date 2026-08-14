use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstalledPackage {
    pub freedeb_name: String,
    pub dpkg_name: String,
    pub version: String,
    pub source_url: String,
    pub installed_at: DateTime<Utc>,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Registry {
    packages: Vec<InstalledPackage>,
}

impl Registry {
    pub fn load() -> Result<Self> {
        let path = registry_path()?;
        if !path.exists() {
            return Ok(Self::default());
        }
        let data = fs::read_to_string(&path)?;
        Ok(serde_json::from_str(&data).unwrap_or_default())
    }

    pub fn save(&self) -> Result<()> {
        let path = registry_path()?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, serde_json::to_string_pretty(self)?)?;
        Ok(())
    }

    pub fn upsert(&mut self, pkg: InstalledPackage) {
        self.packages.retain(|p| p.freedeb_name != pkg.freedeb_name);
        self.packages.push(pkg);
    }

    pub fn remove(&mut self, freedeb_name: &str) {
        self.packages.retain(|p| p.freedeb_name != freedeb_name);
    }

    pub fn find(&self, freedeb_name: &str) -> Option<&InstalledPackage> {
        self.packages.iter().find(|p| p.freedeb_name == freedeb_name)
    }

    pub fn all(&self) -> &[InstalledPackage] {
        &self.packages
    }
}

fn base_dir() -> Result<PathBuf> {
    let dir = dirs::data_local_dir()
        .ok_or_else(|| anyhow::anyhow!("could not resolve local data directory"))?
        .join("freedeb");
    Ok(dir)
}

fn registry_path() -> Result<PathBuf> {
    Ok(base_dir()?.join("registry.json"))
}

pub fn cache_path() -> Result<PathBuf> {
    Ok(base_dir()?.join("index-cache.json"))
}