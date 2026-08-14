use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "freedeb", version, about = "Install .deb packages hosted on freedeb")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Download, verify, and install a package
    Install { name: String },
    /// Remove an installed freedeb package
    Remove {
        name: String,
        /// Also purge configuration files
        #[arg(long)]
        purge: bool,
    },
    /// Refresh the local package index
    Update,
    /// Upgrade one package, or all freedeb packages if no name is given
    Upgrade { name: Option<String> },
    /// List packages installed via freedeb
    List,
}

pub mod commands {
    use crate::api;
    use crate::backend::IInstallBackend;
    use crate::registry::{InstalledPackage, Registry};
    use anyhow::{bail, Context, Result};
    use colored::Colorize;
    use sha2::{Digest, Sha256};
    use std::fs;
    use std::io::Write;

    pub fn install(
        name: &str,
        backend: &dyn IInstallBackend,
        reg: &mut Registry,
    ) -> Result<()> {
        println!("{} Looking up '{}'...", "==>".blue().bold(), name);
        let entry = api::fetch_package_info(name)
            .with_context(|| format!("package '{name}' not found in the freedeb index"))?;

        let tmp_path = std::env::temp_dir().join(format!("{}-{}.deb", entry.name, entry.version));
        println!("{} Downloading {} v{}...", "==>".blue().bold(), entry.name, entry.version);
        api::download_file(&entry.deb_url, &tmp_path)?;

        println!("{} Verifying checksum...", "==>".blue().bold());
        verify_sha256(&tmp_path, &entry.sha256)?;

        println!("{} Installing via apt...", "==>".blue().bold());
        let dpkg_name = backend.install(&tmp_path)?;
        backend.hold(&dpkg_name)?;

        reg.upsert(InstalledPackage {
            freedeb_name: entry.name.clone(),
            dpkg_name,
            version: entry.version.clone(),
            source_url: entry.deb_url.clone(),
            installed_at: chrono::Utc::now(),
        });
        reg.save()?;

        let _ = fs::remove_file(&tmp_path);
        println!("{} Installed {} v{}", "✔".green().bold(), entry.name, entry.version);
        Ok(())
    }

    pub fn remove(
        name: &str,
        purge: bool,
        backend: &dyn IInstallBackend,
        reg: &mut Registry,
    ) -> Result<()> {
        let pkg = reg
            .find(name)
            .with_context(|| format!("'{name}' was not installed via freedeb"))?
            .clone();

        backend.unhold(&pkg.dpkg_name)?;
        backend.remove(&pkg.dpkg_name, purge)?;
        reg.remove(name);
        reg.save()?;

        println!("{} Removed {}", "✔".green().bold(), name);
        Ok(())
    }

    pub fn update() -> Result<()> {
        println!("{} Refreshing freedeb index...", "==>".blue().bold());
        let index = api::fetch_index()?;
        let cache_path = crate::registry::cache_path()?;
        let mut f = fs::File::create(&cache_path)?;
        f.write_all(serde_json::to_string_pretty(&index)?.as_bytes())?;
        println!("{} Index updated ({} packages)", "✔".green().bold(), index.len());
        Ok(())
    }

    pub fn upgrade(
        name: Option<&str>,
        backend: &dyn IInstallBackend,
        reg: &mut Registry,
    ) -> Result<()> {
        let targets: Vec<InstalledPackage> = match name {
            Some(n) => vec![reg
                .find(n)
                .with_context(|| format!("'{n}' was not installed via freedeb"))?
                .clone()],
            None => reg.all().to_vec(),
        };

        if targets.is_empty() {
            println!("Nothing to upgrade.");
            return Ok(());
        }

        for pkg in targets {
            let entry = api::fetch_package_info(&pkg.freedeb_name)?;
            if entry.version == pkg.version {
                println!("{} {} is up to date ({})", "==>".blue().bold(), pkg.freedeb_name, pkg.version);
                continue;
            }

            println!(
                "{} Upgrading {} {} -> {}",
                "==>".blue().bold(),
                pkg.freedeb_name,
                pkg.version,
                entry.version
            );

            let tmp_path =
                std::env::temp_dir().join(format!("{}-{}.deb", entry.name, entry.version));
            api::download_file(&entry.deb_url, &tmp_path)?;
            verify_sha256(&tmp_path, &entry.sha256)?;

            backend.unhold(&pkg.dpkg_name)?;
            let dpkg_name = backend.install(&tmp_path)?;
            backend.hold(&dpkg_name)?;

            reg.upsert(InstalledPackage {
                freedeb_name: entry.name.clone(),
                dpkg_name,
                version: entry.version.clone(),
                source_url: entry.deb_url.clone(),
                installed_at: chrono::Utc::now(),
            });

            let _ = fs::remove_file(&tmp_path);
            println!("{} Upgraded {}", "✔".green().bold(), entry.name);
        }

        reg.save()?;
        Ok(())
    }

    pub fn list(reg: &Registry) {
        let pkgs = reg.all();
        if pkgs.is_empty() {
            println!("No packages installed via freedeb.");
            return;
        }
        for p in pkgs {
            println!(
                "{}  {}  ({})",
                p.freedeb_name.bold(),
                p.version,
                p.dpkg_name.dimmed()
            );
        }
    }

    fn verify_sha256(path: &std::path::Path, expected: &str) -> Result<()> {
        let bytes = fs::read(path)?;
        let mut hasher = Sha256::new();
        hasher.update(&bytes);
        let actual = format!("{:x}", hasher.finalize());
        if actual != expected.to_lowercase() {
            bail!("checksum mismatch: expected {expected}, got {actual}");
        }
        Ok(())
    }
}