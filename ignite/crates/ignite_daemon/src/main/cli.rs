//! Connects the CLI worker supervisors to the daemon’s launch, health and ticket loops.

use std::sync::Arc;
use std::thread;
use std::time::Duration;

use ignite_core::cli::CliApp;
use ignite_core::traits::Result;

use super::assemble::{Base, Desks, Machinery};
use super::loops::Parts;
use crate::clid::health::{Health, HealthEffects, Quota};
use crate::clid::start::TurnLauncher;
use crate::clid::{self, CliDaemon, CliSetup, SupervisedTurns};
use crate::cloud_launch::{
    CloudLauncher, CodexCloud, LaunchDrain, LauncherParts, ProgramCli, ProgramCodex,
};
use crate::dispatchd::HeadlessDispatch;
use crate::doctor::{Host as _, NativeHost};
use crate::pool::Pool;
use crate::server::Context;
use crate::server::Drain;

/// How long the `ignite-cli` loop may go without finishing a round before `ignite doctor` calls
/// it stuck. A round reads each running turn's log and may release a ticket through the hub.
const CLI_STALLS_AFTER: Duration = Duration::from_mins(10);
/// How often the health loop looks for a probe that is due.
const HEALTH_EVERY: Duration = Duration::from_secs(30);
/// A round of the health loop runs one probe turn per app, each of which its supervisor ends
/// after `clid::health::PROBE_HANG_S`.
const HEALTH_STALLS_AFTER: Duration = Duration::from_mins(30);
/// The name the health loop registers under.
const HEALTH_LOOP: &str = "ignite-cli-health";
/// How often the daemon asks for tickets. A step asks the hub for tickets only
/// while a ticket tree is free.
const DISPATCH_EVERY: Duration = Duration::from_secs(10);
/// A dispatch round asks for a batch of workers and reads each reserved ticket.
const DISPATCH_STALLS_AFTER: Duration = Duration::from_mins(10);
/// The name the dispatch loop registers under.
const DISPATCH_LOOP: &str = "ignite-cli-dispatch";
/// How often the cloud launcher follows its sessions and asks for cloud work.
const CLOUD_EVERY: Duration = Duration::from_secs(15);
/// A round of the cloud launcher runs at most two short turns, each with a hang limit of five
/// minutes, and sends a few messages.
const CLOUD_STALLS_AFTER: Duration = Duration::from_mins(20);
/// The Ignite session a cloud launch turn's cost is recorded under.
const CLOUD_LAUNCH_SESSION: &str = "cloud-launcher";

/// The CLI pool and what its loops need.
pub struct CliMode {
    daemon: Arc<CliDaemon>,
    health: Arc<Health>,
    providers: Vec<(String, Arc<dyn CliApp>)>,
    headless_dispatch: Arc<HeadlessDispatch>,
    ctx: Context,
    /// The cloud launcher of each account, on the machine `[pool.cloud] launcher` names.
    cloud: Vec<Arc<CloudLauncher>>,
}

/// What a restart into a new build waits for: the server's verbs and, on the machine that
/// launches cloud sessions, each account's launch in progress.
pub fn restart_drain(cli: Option<&CliMode>, server: Arc<dyn Drain>) -> Arc<dyn Drain> {
    let launchers = cli.map_or(&[][..], |cli| &cli.cloud);
    launchers.iter().cloned().fold(server, |server, launcher| {
        Arc::new(LaunchDrain { launcher, server })
    })
}

/// Builds the CLI pool when `ignite.toml` gives any app a CLI program, starts the turns a
/// stopped daemon recorded and never started, and connects the pool to headless dispatch.
/// Returns `None` when no app has a program.
pub fn cli_mode(
    base: &Base,
    ctx: &Context,
    machinery: &Machinery,
    desks: &Desks,
) -> Result<Option<Arc<CliMode>>> {
    let checkout = base.options.repo.clone();
    let mut setup = CliSetup::from_config(checkout.clone(), &base.config);
    let missing = setup.retain_installed(|program| NativeHost.tool_path(program).is_some());
    for app in &missing {
        eprintln!("ignite: {app} is not in CLI mode here: its program is not on the PATH");
    }
    if setup.apps.is_empty() {
        return Ok(None);
    }
    let providers = setup
        .apps
        .iter()
        .map(|(name, setup)| (name.clone(), setup.app.clone()))
        .collect();
    let home = base.options.home.root.clone();
    let pool = Arc::new(Pool::new(base.open()?));
    // A probe turn is one short model turn that uses almost no CPU, so it starts without the
    // scheduler too: on a machine whose cores builds hold, it used to wait minutes for a core
    // while the app's slots stayed withheld.
    let health = Arc::new(
        Health::new(pool.clone(), home.clone(), base.options.hostname.clone()).with_probe_launcher(
            Arc::new(crate::supervise::Unscheduled(machinery.supervised.clone())),
        ),
    );
    let cloud = CloudLauncher::providers(&base.config)
        .iter()
        .filter_map(|provider| {
            cloud_launcher(base, ctx, machinery, pool.clone(), health.clone(), provider)
        })
        .map(Arc::new)
        .collect();
    // Turns start without the scheduler: the CLI program itself uses little CPU, and the
    // builds and checks it asks for take their cores through Ignite's verbs.
    let turns = Arc::new(SupervisedTurns::new(
        TurnLauncher::new(
            machinery.supervised.clone(),
            &base.options.ignite,
            home.clone(),
            checkout.clone(),
        ),
        home,
    ));
    let daemon = Arc::new(
        CliDaemon::new(setup, pool, desks.host.clone(), base.clock.clone(), turns)
            .with_effects(Arc::new(HealthEffects {
                health: health.clone(),
                ctx: ctx.clone(),
            }))
            .with_machine(base.machine.clone())
            .with_version(&base.options.version),
    );
    match daemon.recover() {
        Ok(0) => {}
        Ok(started) => eprintln!("ignite: started {started} CLI turns a stopped daemon recorded"),
        Err(error) => eprintln!("ignite: CLI turns not recovered at start: {error}"),
    }
    desks
        .headless_dispatch
        .set_cli(daemon.clone(), &base.config);
    Ok(Some(Arc::new(CliMode {
        daemon,
        health,
        providers,
        headless_dispatch: desks.headless_dispatch.clone(),
        ctx: ctx.clone(),
        cloud,
    })))
}

/// `provider`'s cloud launcher when this machine is `[pool.cloud] launcher`. Its launch turns run
/// under the supervisor without the scheduler, as worker turns and probe turns do ([`ProgramCli`]), and their cost goes to the hub's
/// metrics as a worker turn's does.
fn cloud_launcher(
    base: &Base,
    ctx: &Context,
    machinery: &Machinery,
    pool: Arc<Pool>,
    health: Arc<Health>,
    provider: &str,
) -> Option<CloudLauncher> {
    let cost_provider = provider.to_owned();
    let costs_ctx = ctx.clone();
    let limit_ctx = ctx.clone();
    let session = ignite_core::ids::SessionId::new(CLOUD_LAUNCH_SESSION).ok()?;
    let costs = move |ticket: &ignite_core::ids::TicketId,
                      events: &ignite_core::cli::TurnEvents| {
        let recorded = clid::health::record_turn(
            &pool,
            &costs_ctx,
            &cost_provider,
            &session,
            Some(ticket),
            1,
            events,
        );
        if let Err(error) = recorded {
            eprintln!("ignite: the cost of a cloud launch turn was not queued: {error}");
        }
    };
    let on_plan_limit =
        move |provider: &str, window: Option<&str>, samples: &[ignite_core::cli::UsageSample]| {
            if let Err(error) =
                health.plan_limit(&limit_ctx, provider, window, samples, limit_ctx.clock.now())
            {
                eprintln!("ignite: the cloud launch plan-limit sample was not stored: {error}");
            }
        };
    CloudLauncher::new(
        &base.config,
        &base.options.hostname,
        LauncherParts {
            provider: provider.to_owned(),
            machine: base.machine.clone(),
            os: base.os,
            hub: base.client.clone(),
            cli: Arc::new(ProgramCli {
                supervised: machinery.supervised.clone(),
                cwd: base.options.repo.clone(),
                env: base
                    .config
                    .cli_program(provider)
                    .map_or_else(Vec::new, clid::start::program_env),
            }),
            codex: base
                .config
                .pool
                .cloud
                .as_ref()
                .and_then(|cloud| cloud.codex.as_ref())
                .map(|driver| {
                    Arc::new(ProgramCodex {
                        command: vec![driver.program.clone()],
                        cwd: base.options.repo.clone(),
                    }) as Arc<dyn CodexCloud>
                }),
            clock: base.clock.clone(),
            costs: Box::new(costs),
            on_plan_limit: Some(Box::new(on_plan_limit)),
            home: base.options.home.root.clone(),
        },
    )
}

impl CliMode {
    /// Starts the `ignite-cli`, `ignite-cli-health` and `ignite-cli-dispatch` loops.
    pub fn spawn(&self, parts: &Parts, handles: Arc<crate::handles::Handles>) {
        let daemon = self.daemon.clone();
        self.health.register_worker_handles(handles.clone());
        parts.start_loop(clid::LOOP, CLI_STALLS_AFTER, move |ticker| {
            handles.register_cli_loop(thread::current());
            loop {
                ticker.round(|| {
                    daemon.step().map_err(|error| {
                        eprintln!("ignite: CLI turns: {error}");
                        format!("CLI turns: {error}")
                    })
                });
                thread::park_timeout(Duration::from_secs_f64(clid::STEP_S));
            }
        });
        let (health, apps, ctx) = (
            self.health.clone(),
            self.providers.clone(),
            self.ctx.clone(),
        );
        parts.start_loop(HEALTH_LOOP, HEALTH_STALLS_AFTER, move |ticker| {
            loop {
                ticker.round(|| {
                    let running: Vec<_> = apps
                        .iter()
                        .map(|(name, app)| (name.as_str(), app.as_ref()))
                        .collect();
                    health.tick(&ctx, &running);
                    Ok(())
                });
                thread::sleep(HEALTH_EVERY);
            }
        });
        for (name, _) in &self.providers {
            let Some(mut quota) = Quota::for_launcher(&self.health, &self.ctx, name) else {
                continue;
            };
            let (health, ctx) = (self.health.clone(), self.ctx.clone());
            let (cloud, name) = (self.cloud.clone(), name.clone());
            parts.start_loop(
                String::leak(quota.loop_name.clone()),
                quota.stalls_after,
                move |ticker| {
                    loop {
                        let in_cloud = cloud.iter().any(|c| c.follows_sessions_of(&name));
                        ticker.round(|| quota.tick(&health, &ctx, in_cloud));
                        thread::sleep(HEALTH_EVERY);
                    }
                },
            );
        }
        // A loop's name lasts as long as the process, which starts each loop once.
        for launcher in &self.cloud {
            let launcher = launcher.clone();
            parts.start_loop(
                String::leak(launcher.loop_name()),
                CLOUD_STALLS_AFTER,
                move |ticker| {
                    loop {
                        // The hub's reason for giving no ticket is shown after the round in
                        // `ignite status`, so an idle cloud slot says why it is idle.
                        let reason = ticker.round(|| {
                            launcher.round().map_err(|error| {
                                eprintln!("ignite: cloud launcher: {error}");
                                format!("cloud launcher: {error}")
                            })
                        });
                        ticker.note(
                            reason
                                .flatten()
                                .map(|reason| format!("no ticket: {reason}")),
                        );
                        thread::sleep(CLOUD_EVERY);
                    }
                },
            );
        }
        let (headless_dispatch, ctx) = (self.headless_dispatch.clone(), self.ctx.clone());
        parts.start_loop(DISPATCH_LOOP, DISPATCH_STALLS_AFTER, move |ticker| {
            loop {
                ticker.round(|| {
                    if headless_dispatch.cli_apps().next().is_some() {
                        headless_dispatch.tick(&ctx);
                    }
                    Ok(())
                });
                thread::sleep(DISPATCH_EVERY);
            }
        });
    }
}
