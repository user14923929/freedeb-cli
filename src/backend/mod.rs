pub mod apt;

use anyhow::Result;
use std::path::Path;

/// Abstraction over the system package manager used to install/remove
/// freedeb-sourced .deb files. Mirrors the IBackend pattern used across
/// the rest of the Forge ecosystem.
pub trait IInstallBackend {
    /// Installs the given .deb file and returns the resulting dpkg package name.
    fn install(&self, deb_path: &Path) -> Result<String>;
    fn remove(&self, dpkg_name: &str, purge: bool) -> Result<()>;
    fn hold(&self, dpkg_name: &str) -> Result<()>;
    fn unhold(&self, dpkg_name: &str) -> Result<()>;
}