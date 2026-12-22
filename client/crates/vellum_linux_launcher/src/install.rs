//! Install the host and game from one signed release. Publish the executable last
//! so a failed first download cannot bypass setup on the next launch.

use std::sync::atomic::{AtomicBool, Ordering};

use vellum_update::bootstrap::Release;
use vellum_update::fetch::Http;
use vellum_update::host_replace::{
    GROUP, HOST_VERSION, HostVersion, Kind, RunningHost, codesign_verify,
};
use vellum_update::{BootstrapConfig, BootstrapStage, write_atomic};

use crate::config::Config;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Progress {
    Checking,
    Host {
        downloaded_bytes: u64,
        total_bytes: u64,
    },
    Game(BootstrapStage),
    Installing,
}

pub fn install(
    config: &Config,
    update: &BootstrapConfig,
    http: &dyn Http,
    cancel: &AtomicBool,
    mut report: impl FnMut(Progress),
) -> Result<(), Box<dyn std::error::Error>> {
    report(Progress::Checking);
    let release = Release::fetch(update, http, cancel)?;
    let manifest = release.manifest();
    let host = manifest
        .host
        .as_ref()
        .ok_or("The release has no desktop host.")?;
    if host.interface[0] != update.interface_major {
        return Err("The desktop host and game require different interfaces.".into());
    }
    let target = RunningHost {
        kind: Kind::LinuxExe,
        exe: config.executable(),
        path: config.executable(),
        seed_serial: 0,
    };
    let plan = target
        .plan(&manifest.files)
        .map_err(|why| format!("Invalid desktop host: {why:?}"))?;
    let total_bytes = plan[0].file.size;
    report(Progress::Host {
        downloaded_bytes: 0,
        total_bytes,
    });
    release.download(GROUP, "host/vellum_desktop", &mut |downloaded_bytes| {
        report(Progress::Host {
            downloaded_bytes,
            total_bytes,
        });
    })?;
    release.install_base(&mut |stage| report(Progress::Game(stage)))?;
    if cancel.load(Ordering::Relaxed) {
        return Err(vellum_update::BootstrapError::Cancelled.into());
    }
    report(Progress::Installing);
    let version = HostVersion {
        commit: manifest.sha.clone(),
        serial: host.serial,
        local_updates: true,
    };
    write_atomic(
        &config.install_dir.join(HOST_VERSION),
        &serde_json::to_vec(&version)?,
    )?;
    target.install(&update.layout, host, &plan, &codesign_verify)?;
    Ok(())
}
