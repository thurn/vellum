//! A channel manifest shared by the launcher and the first game download.

use std::sync::atomic::AtomicBool;

use super::{
    BootstrapConfig, BootstrapError, BootstrapStage, TRANSFER_ATTEMPTS, check_cancel,
    download_and_install_base, fetch_small, record_current, retry_transfer, store_file,
    verify_manifest, wait,
};
use crate::fetch::Http;
use crate::manifest::{self, File as Listed, Manifest};
use crate::verify::verify_installed_version;

/// A verified channel snapshot. A launcher can stage the host and install the game
/// from one signature even when the channel changes between downloads.
pub struct Release<'a> {
    config: BootstrapConfig,
    http: &'a dyn Http,
    cancel: &'a AtomicBool,
    /// Whether an installer fetched this, so installing it also repairs what is on disk.
    repair: bool,
    parsed: Manifest,
    manifest_bytes: Vec<u8>,
    sig_bytes: Vec<u8>,
}

impl<'a> Release<'a> {
    /// Fetches the channel manifest and verifies its signature, platform and interface.
    pub fn fetch(
        config: &BootstrapConfig,
        http: &'a dyn Http,
        cancel: &'a AtomicBool,
    ) -> Result<Self, BootstrapError> {
        let path =
            manifest::channel_path(&config.channel, &config.platform, config.interface_major);
        let release = Self::fetch_from(config, &path, http, cancel)?;
        manifest::check_interface(&release.parsed, config.interface_major)
            .map_err(|refusal| BootstrapError::Failed(refusal.to_string()))?;
        Ok(release)
    }

    /// Fetches the manifest that installers read ([`manifest::setup_path`]) and verifies its
    /// signature and platform. It may be of any interface major, which replaces the one in
    /// `config`, because it carries the host that goes with its game.
    pub fn fetch_setup(
        config: &BootstrapConfig,
        http: &'a dyn Http,
        cancel: &'a AtomicBool,
    ) -> Result<Self, BootstrapError> {
        let path = manifest::setup_path(&config.channel, &config.platform);
        let mut release = Self::fetch_from(config, &path, http, cancel)?;
        release.config.interface_major = release.parsed.interface[0];
        release.repair = true;
        Ok(release)
    }

    fn fetch_from(
        config: &BootstrapConfig,
        path: &str,
        http: &'a dyn Http,
        cancel: &'a AtomicBool,
    ) -> Result<Self, BootstrapError> {
        check_cancel(cancel)?;
        let manifest_url = format!("{}/{path}", config.origin);
        let sig_url = format!("{manifest_url}.sig");
        let fetch = |url: &str| retry_transfer(http, cancel, |_| fetch_small(http, url, cancel));
        let (mut manifest_bytes, mut sig_bytes) = (fetch(&manifest_url)?, fetch(&sig_url)?);
        // A publish between the two requests leaves a signature of the other manifest.
        for failures in 1..TRANSFER_ATTEMPTS {
            let checked = manifest::verify(&manifest_bytes, &sig_bytes, &config.keys);
            if checked != Err(manifest::Refusal::Signature) {
                break;
            }
            wait(http, cancel, failures)?;
            (manifest_bytes, sig_bytes) = (fetch(&manifest_url)?, fetch(&sig_url)?);
        }

        let parsed = verify_manifest(config, &manifest_bytes, &sig_bytes)?;

        Ok(Self {
            config: config.clone(),
            http,
            cancel,
            repair: false,
            parsed,
            manifest_bytes,
            sig_bytes,
        })
    }

    pub(super) fn into_sha(self) -> String {
        self.parsed.sha
    }

    /// The signed list of files available for download.
    pub fn manifest(&self) -> &Manifest {
        &self.parsed
    }

    /// Stages a signed file in the store, reporting bytes received.
    pub fn download(
        &self,
        group: &str,
        path: &str,
        on_bytes: &mut dyn FnMut(u64),
    ) -> Result<&Listed, BootstrapError> {
        let file = self
            .parsed
            .files
            .iter()
            .find(|f| f.group == group && f.path == path)
            .ok_or_else(|| BootstrapError::Failed(format!("missing {path} in group {group}")))?;
        store_file(&self.config, self.http, file, self.cancel, on_bytes)?;
        Ok(file)
    }

    /// Installs the base group and records this version in current.json.
    pub fn install_base(
        &self,
        on_progress: &mut dyn FnMut(BootstrapStage),
    ) -> Result<(), BootstrapError> {
        let (config, http, cancel, parsed) = (&self.config, self.http, self.cancel, &self.parsed);
        // Check if this version is already completely assembled and valid on disk.
        let expected_library = match config.platform.as_str() {
            p if p.starts_with("macos-") => "libvellum_game.dylib",
            p if p.starts_with("windows-") => "vellum_game.dll",
            _ => "libvellum_game.so",
        };
        let already_installed = verify_installed_version(
            &config.layout,
            &parsed.sha,
            &config.keys,
            &config.platform,
            config.interface_major,
            expected_library,
        )
        .is_ok();

        if already_installed {
            on_progress(BootstrapStage::Installing);
        } else {
            download_and_install_base(
                config,
                http,
                parsed,
                &self.manifest_bytes,
                &self.sig_bytes,
                cancel,
                on_progress,
            )?;
        }

        record_current(config, parsed, &self.manifest_bytes, self.repair)?;
        Ok(())
    }
}
