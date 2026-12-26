//! Keep the installed path independent of networking and hardware probes.

use std::env;
use std::ffi::OsString;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::AtomicBool;

use vellum_update::fetch::{Http, Ureq};
use vellum_update::setup::{self, Progress};
use vellum_update::{BootstrapConfig, Keys, Layout, PUBLIC_CHANNEL, UPDATE_HOST};

use crate::config::{self, Config};
use crate::preflight::PreflightReport;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

pub struct Options {
    reinstall: bool,
    args: Vec<OsString>,
    home: PathBuf,
    config: PathBuf,
    origin: String,
    #[cfg(any(test, feature = "test-hooks"))]
    public_key: Option<PathBuf>,
}

impl Options {
    pub fn parse(args: Vec<OsString>) -> Result<Self> {
        let mut options = Self {
            reinstall: false,
            args: Vec::new(),
            home: env::var_os("HOME").map(PathBuf::from).unwrap_or_default(),
            config: config::default_dir(
                env::var_os("XDG_CONFIG_HOME").map(PathBuf::from),
                env::var_os("HOME").map(PathBuf::from),
            )
            .unwrap_or_default(),
            origin: format!("https://{UPDATE_HOST}"),
            #[cfg(any(test, feature = "test-hooks"))]
            public_key: None,
        };
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            match arg.to_str() {
                Some("--") => {
                    options.args.extend(args);
                    break;
                }
                Some("--reinstall") => options.reinstall = true,
                Some("--headless") => options.args.push("--offscreen".into()),
                #[cfg(any(test, feature = "test-hooks"))]
                Some("--config-dir") => {
                    options.config = args.next().ok_or("--config-dir needs a path")?.into();
                }
                #[cfg(any(test, feature = "test-hooks"))]
                // Test installs use a temporary home so they never write to the real Games folder.
                Some("--data-dir") => {
                    options.home = args.next().ok_or("--data-dir needs a path")?.into();
                }
                #[cfg(any(test, feature = "test-hooks"))]
                Some("--public-key") => {
                    options.public_key =
                        Some(args.next().ok_or("--public-key needs a path")?.into());
                }
                #[cfg(any(test, feature = "test-hooks"))]
                Some("--origin") => {
                    args.next()
                        .and_then(|value| value.into_string().ok())
                        .ok_or("--origin needs a URL")?
                        .trim_end_matches('/')
                        .clone_into(&mut options.origin);
                }
                _ => options.args.push(arg),
            }
        }
        if !options.config.is_absolute() || !options.home.is_absolute() {
            return Err("Could not locate the Vellum configuration or home directory.".into());
        }
        Ok(options)
    }

    #[cfg(any(test, feature = "test-hooks"))]
    fn keys(&self) -> Result<Keys> {
        if let Some(path) = &self.public_key {
            let key = vellum_update::PublicKey::parse(&std::fs::read_to_string(path)?)?;
            return Ok(Keys::one(key));
        }
        Ok(Keys::compiled())
    }

    pub fn prepare<H: Http>(
        &self,
        http: impl FnOnce(&str) -> H,
        available: impl Fn(&str) -> bool,
        cancel: &AtomicBool,
        progress: impl FnMut(Progress),
    ) -> Result<Command> {
        let config = Config::read(&self.config, &self.home)?;
        if self.reinstall || !config.installed() {
            let report = PreflightReport::check(&config.install_dir, available);
            if !report.ready() {
                return Err(report.to_string().into());
            }
            self.install(&config, &http(&self.origin), cancel, progress)?;
        }
        Ok(self.command(&config))
    }

    fn command(&self, config: &Config) -> Command {
        let mut command = Command::new(config.executable());
        command.args(&self.args);
        command
    }

    #[cfg(target_os = "linux")]
    pub fn interactive(self) -> Result<Command> {
        let config = Config::read(&self.config, &self.home)?;
        if !self.reinstall && config.installed() {
            return Ok(self.command(&config));
        }
        let mut events = winit::event_loop::EventLoop::new()?;
        let result = crate::ui::run(
            &mut events,
            Some(crate::ui::Location::new(
                self.home.clone(),
                &config.install_dir,
            )),
            move |path, cancel, report| {
                let config = Config {
                    install_dir: path.expect("installer chose a directory"),
                };
                self.install(&config, &http(&self.origin), cancel, report)
                    .map_err(|error| vellum_update::BootstrapError::Failed(error.to_string()))?;
                Ok(self.command(&config))
            },
        );
        Ok(result?)
    }

    fn install(
        &self,
        config: &Config,
        http: &dyn Http,
        cancel: &AtomicBool,
        mut progress: impl FnMut(Progress),
    ) -> Result<()> {
        let update = BootstrapConfig {
            origin: self.origin.clone(),
            channel: PUBLIC_CHANNEL.to_owned(),
            platform: "linux-x64".to_owned(),
            interface_major: 0,
            #[cfg(any(test, feature = "test-hooks"))]
            keys: self.keys()?,
            #[cfg(not(any(test, feature = "test-hooks")))]
            keys: Keys::compiled(),
            layout: Layout::new(&config.install_dir),
        };
        setup::install(
            &update,
            &config.executable(),
            true,
            http,
            cancel,
            &mut progress,
        )
        .map_err(setup::explain)?;
        config.save(&self.config)?;
        Ok(())
    }
}

/// Construct the HTTP client only when a download is needed.
pub fn http(origin: &str) -> Ureq {
    let commit = option_env!("VELLUM_COMMIT").unwrap_or("launcher");
    #[cfg(feature = "test-hooks")]
    {
        Ureq::for_test_origin(commit, origin)
    }
    #[cfg(not(feature = "test-hooks"))]
    {
        let _ = origin;
        Ureq::for_setup(commit)
    }
}
