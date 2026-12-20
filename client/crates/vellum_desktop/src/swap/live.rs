//! A live update of one desktop window. Only the event thread handles the native
//! window. Workers receive owned paths and clients without a native surface.

use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Instant;

use super::{Kind, Library, Swapper, TRIAL_NS, Trial, Version};
use crate::client::{Client, Detached, Libraries, LoadedLibrary, Stage, Start};
use vellum_update::is_name;

/// The event loop only polls. A clean process exit waits for any pending disk
/// write before letting the launch guard clear the trial.
pub(super) struct Job<T>(Receiver<T>);

impl<T: Send + 'static> Job<T> {
    pub(super) fn start(work: impl FnOnce() -> T + Send + 'static) -> Self {
        let (send, receive) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = send.send(work());
        });
        Self(receive)
    }

    pub(super) fn poll(&self) -> Result<Option<T>, String> {
        match self.0.try_recv() {
            Ok(value) => Ok(Some(value)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err("the update worker stopped".into()),
        }
    }

    fn finish(self) -> Option<T> {
        self.0.recv().ok()
    }
}

enum Candidate {
    Prepared(Detached),
    // Older clients accept state only at construction and require the main thread.
    Legacy(LoadedLibrary),
}

struct Pending {
    target: Version,
    commit: String,
    asked: u64,
    generation: u64,
    work: Job<Option<Candidate>>,
}

pub struct Live {
    pub swapper: Swapper,
    pending: Option<Pending>,
    retiring: Option<Job<bool>>,
    promoting: Option<Job<Result<bool, String>>>,
    first: Option<Instant>,
    #[cfg(feature = "test-hooks")]
    pub probe: super::probe::Probe,
}

impl Live {
    pub fn new(swapper: Swapper) -> Self {
        Self {
            swapper,
            pending: None,
            retiring: None,
            promoting: None,
            first: None,
            #[cfg(feature = "test-hooks")]
            probe: super::probe::Probe::default(),
        }
    }

    pub fn busy(&self) -> bool {
        self.pending.is_some() || self.retiring.is_some() || self.promoting.is_some()
    }

    pub fn ticking(&self) -> bool {
        self.busy() || self.swapper.on_trial()
    }

    pub fn finish(&mut self) {
        #[cfg(feature = "test-hooks")]
        self.probe.cancel();
        if let Some(pending) = self.pending.take() {
            drop(pending.work.finish());
            self.swapper.cancel(&pending.commit, false);
        }
        if let Some(job) = self.retiring.take() {
            job.finish();
        }
        if let Some(job) = self.promoting.take() {
            let _ = job.finish();
        }
    }

    /// Ask for the replacement's first presentation immediately. A skipped
    /// present is retried on the next regular tick and never starts the trial.
    pub fn present<L: Library<Client = Client> + ?Sized>(
        &mut self,
        library: &mut L,
        client: &mut Client,
        clock: crate::frames::Clock,
        fullscreen: bool,
    ) -> Result<(), String> {
        if self.first.is_some() {
            let (_, drawn) = client.frame(clock.now(), fullscreen);
            self.after_frame(library, client, drawn.then(|| clock.now()))?;
        }
        Ok(())
    }

    /// A frame of the running client, never the worker's texture draw.
    pub fn after_frame<L: Library<Client = Client> + ?Sized>(
        &mut self,
        library: &mut L,
        client: &mut Client,
        drawn: Option<u64>,
    ) -> Result<(), String> {
        if drawn.is_some()
            && let Some(first) = self.first.take()
        {
            eprintln!(
                "swap: first present {:.3} ms",
                first.elapsed().as_secs_f64() * 1000.0
            );
            #[cfg(feature = "test-hooks")]
            if let Some(bytes) = client.handoff() {
                println!("test-hook: first-state {}", String::from_utf8_lossy(&bytes));
            }
        }
        #[cfg(feature = "test-hooks")]
        self.probe.after_frame(drawn.is_some());
        if let Some(job) = &self.retiring
            && let Some(replaced) = job.poll()?
        {
            self.retiring = None;
            if replaced {
                client.retired();
            }
        }
        if let Some(job) = &self.promoting {
            let Some(result) = job.poll()? else {
                return Ok(());
            };
            self.promoting = None;
            match result {
                Ok(false) => {
                    return self
                        .swapper
                        .reject(library, client, "the trial version was revoked");
                }
                Err(error) => eprintln!("swap: could not promote the trial: {error}"),
                Ok(true) => {}
            }
            self.swapper.trial = None;
            return Ok(());
        }
        if self.swapper.on_trial() && client.failed() {
            self.first = None;
            // A rollback can load the previous library again. It must have
            // released its process-wide services before the next start.
            self.finish();
        } else if let Some(trial) = &self.swapper.trial
            && let (Some(commit), Some(first), Some(now)) =
                (&trial.commit, trial.first_frame, drawn)
            && now.saturating_sub(first) >= TRIAL_NS
        {
            let swapper = self.swapper.clone();
            let previous = trial.previous.clone();
            let commit = commit.clone();
            self.promoting = Some(Job::start(move || swapper.promote(&commit, &previous)));
            return Ok(());
        }
        self.swapper.after_frame(library, client, drawn)
    }

    /// Runs after platform requests, so a quit or a reload takes precedence
    /// even if preparation completed while the frame was drawing.
    pub fn between<A: FnMut(&mut Client) -> Result<(), String>>(
        &mut self,
        libraries: &mut Libraries<'_, A>,
        client: &mut Client,
        asked: Option<Kind>,
        now: u64,
        size: (u32, u32),
        scale: f32,
    ) -> Result<(), String> {
        if let Some(kind) = asked {
            // A library asks for a swap while Start is not ready only in the middle of a game,
            // once the new version has replayed the game's save (`--check-resume`). A client
            // prepared beside the running one would resume that save while the running one
            // still plays it, so the running client closes first, as with older libraries.
            if matches!(kind, Kind::Reload(_)) || client.swap_ready().unwrap_or_default() == 0 {
                self.finish();
                return self.swapper.request(libraries, client, kind, now);
            }
            if let Kind::Swap(commit) = kind
                && !self.ticking()
                && is_name(&commit)
                && self.swapper.running.commit.as_deref() != Some(&commit)
            {
                let stage = Stage {
                    tier: client.swap_ready().unwrap_or_default().max(1),
                    generation: libraries.wake.reserve(),
                    size,
                    scale,
                };
                self.prepare(libraries, commit, now, stage);
            }
        }
        let Some(pending) = &self.pending else {
            return Ok(());
        };
        if client.swap_ready().unwrap_or_default() == 0 {
            return Ok(());
        }
        let Some(result) = pending.work.poll()? else {
            return Ok(());
        };
        let Some(pending) = self.pending.take() else {
            unreachable!()
        };
        let Some(candidate) = result else {
            return Ok(());
        };
        self.cutover(libraries, client, pending, candidate)
    }

    fn prepare<A>(
        &mut self,
        libraries: &Libraries<'_, A>,
        commit: String,
        asked: u64,
        stage: Stage,
    ) {
        let target = self.swapper.downloaded(&commit);
        let version = target.clone();
        let swapper = self.swapper.clone();
        let sha = commit.clone();
        let validator = libraries.validator.clone();
        let data_dir = libraries.data_dir.to_owned();
        let fixture = libraries.fixture.map(str::to_owned);
        let channel = libraries.channel.map(str::to_owned);
        let display_hz = libraries.display_hz;
        let wake = libraries.wake;
        let windowed = libraries.windowed;
        #[cfg(feature = "test-hooks")]
        let gate = self.probe.hold("preparation");
        let work = Job::start(move || {
            #[cfg(feature = "test-hooks")]
            gate.wait();
            let started = Instant::now();
            let record = swapper.write(|current| {
                if current.is_bad(&sha) {
                    return false;
                }
                current.pending = Some(sha.clone());
                true
            });
            if !matches!(record, Ok(true)) {
                eprintln!("swap: cannot record a trial for {sha}: {record:?}");
                return None;
            }
            let result = LoadedLibrary::load(&validator, &version).and_then(|loaded| {
                if loaded.api.vellum_client_prepare.is_none() {
                    return Ok(Candidate::Legacy(loaded));
                }
                let start = Start {
                    windowed,
                    data_dir: &data_dir,
                    version_dir: loaded.version_dir.as_deref(),
                    fixture: fixture.as_deref(),
                    display_hz,
                    wake,
                    handoff: None,
                    channel: channel.as_deref(),
                    recovery_reason: None,
                };
                Detached::prepare(&loaded.api, &start, stage).map(Candidate::Prepared)
            });
            eprintln!(
                "swap: preparation {:.3} ms",
                started.elapsed().as_secs_f64() * 1000.0
            );
            match result {
                Ok(candidate) => Some(candidate),
                Err(error) => {
                    eprintln!("swap: {sha} failed during preparation: {error}");
                    swapper.cancel(&sha, true);
                    None
                }
            }
        });
        self.pending = Some(Pending {
            target,
            commit,
            asked,
            generation: stage.generation,
            work,
        });
    }

    fn cutover<A: FnMut(&mut Client) -> Result<(), String>>(
        &mut self,
        libraries: &mut Libraries<'_, A>,
        client: &mut Client,
        pending: Pending,
        candidate: Candidate,
    ) -> Result<(), String> {
        let start = Instant::now();
        let Pending {
            commit,
            target,
            generation,
            asked,
            ..
        } = pending;
        let prepared = matches!(candidate, Candidate::Prepared(_));
        let mut next = match candidate {
            Candidate::Prepared(prepared) => prepared.take(),
            Candidate::Legacy(loaded) => {
                let handoff = client.handoff();
                match libraries.start(loaded, &target, handoff.as_deref(), None, generation) {
                    Ok(next) => next,
                    Err(error) => {
                        self.discard(commit, None, error);
                        return Ok(());
                    }
                }
            }
        };
        // Win32 flip-model swap chains require exclusive ownership of the HWND.
        // The same detach keeps Metal, Wayland and X11 handles on this thread.
        client.surface_lost();
        let attached = libraries.attach(&mut next).and_then(|()| {
            if prepared {
                let bytes = client
                    .handoff()
                    .ok_or("the running client gave no handoff")?;
                next.activate(&bytes)?;
                #[cfg(feature = "test-hooks")]
                println!(
                    "test-hook: handoff-before {}",
                    String::from_utf8_lossy(&bytes)
                );
            }
            Ok(())
        });
        if let Err(error) = attached {
            let discard = if prepared {
                Some(next.detach())
            } else {
                next.close();
                None
            };
            self.discard(commit, discard, error);
            return libraries.attach(client);
        }
        libraries.wake.activate(generation);
        let old = std::mem::replace(client, next).detach();
        let previous = std::mem::replace(&mut self.swapper.running, target);
        self.swapper.trial = Some(Trial {
            commit: Some(commit),
            previous,
            asked: Some(asked),
            first_frame: None,
        });
        #[cfg(feature = "test-hooks")]
        let gate = self.probe.hold("retirement");
        self.retiring = Some(Job::start(move || {
            #[cfg(feature = "test-hooks")]
            gate.wait();
            old.retire();
            true
        }));
        self.first = Some(Instant::now());
        eprintln!(
            "swap: handoff {:.3} ms",
            start.elapsed().as_secs_f64() * 1000.0
        );
        Ok(())
    }

    fn discard(&mut self, commit: String, candidate: Option<Detached>, error: String) {
        let swapper = self.swapper.clone();
        self.retiring = Some(Job::start(move || {
            eprintln!("swap: {commit} failed at handoff: {error}");
            swapper.cancel(&commit, true);
            drop(candidate);
            false
        }));
    }
}

impl Drop for Live {
    fn drop(&mut self) {
        self.finish();
    }
}

impl Swapper {
    fn cancel(&self, commit: &str, bad: bool) {
        if let Err(error) = self.write(|current| {
            if current.pending.as_deref() != Some(commit) {
                return false;
            }
            current.pending = None;
            if bad {
                current.mark_bad(commit);
            }
            true
        }) {
            eprintln!("swap: could not cancel the trial of {commit}: {error}");
        }
    }
}
