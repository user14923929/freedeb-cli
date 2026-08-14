use super::IInstallBackend;
use anyhow::{bail, Context, Result};
use std::path::Path;
use std::process::Command;

pub struct AptBackend;

impl AptBackend {
    pub fn new() -> Self {
        Self
    }
}

impl IInstallBackend for AptBackend {
    fn install(&self, deb_path: &Path) -> Result<String> {
        // apt install (not dpkg -i) resolves missing dependencies automatically.
        let status = Command::new("sudo")
            .args(["apt", "install", "-y"])
            .arg(deb_path)
            .status()
            .context("failed to invoke apt")?;

        if !status.success() {
            bail!("apt install failed with status {status}");
        }

        dpkg_name_from_deb(deb_path)
    }

    fn remove(&self, dpkg_name: &str, purge: bool) -> Result<()> {
        let subcmd = if purge { "purge" } else { "remove" };
        let status = Command::new("sudo")
            .args(["apt", subcmd, "-y", dpkg_name])
            .status()
            .context("failed to invoke apt")?;

        if !status.success() {
            bail!("apt {subcmd} failed with status {status}");
        }
        Ok(())
    }

    fn hold(&self, dpkg_name: &str) -> Result<()> {
        let status = Command::new("sudo")
            .args(["apt-mark", "hold", dpkg_name])
            .status()
            .context("failed to invoke apt-mark")?;
        if !status.success() {
            bail!("apt-mark hold failed with status {status}");
        }
        Ok(())
    }

    fn unhold(&self, dpkg_name: &str) -> Result<()> {
        let status = Command::new("sudo")
            .args(["apt-mark", "unhold", dpkg_name])
            .status()
            .context("failed to invoke apt-mark")?;
        if !status.success() {
            bail!("apt-mark unhold failed with status {status}");
        }
        Ok(())
    }
}

/// Reads the Package field out of the .deb control archive to get the
/// canonical dpkg package name (which may differ from the freedeb name).
fn dpkg_name_from_deb(deb_path: &Path) -> Result<String> {
    let output = Command::new("dpkg-deb")
        .args(["-f"])
        .arg(deb_path)
        .arg("Package")
        .output()
        .context("failed to invoke dpkg-deb")?;

    if !output.status.success() {
        bail!("dpkg-deb -f failed");
    }

    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}