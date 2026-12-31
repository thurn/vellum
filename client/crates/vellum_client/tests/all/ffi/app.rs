//! An app started as `vellum_client_new` starts one, with the installed modes' rules, and
//! driven by presses, for the multiplayer tests.

use std::path::Path;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

use super::*;
use kit_frame::frame::{Role, StateBits};
use kit_probe::agent::{press_point, pressable};
use vellum_client::app::AppModes;
use vellum_client::ffi::{
    VELLUM_BUTTON_PRIMARY, VELLUM_PHASE_DOWN, VELLUM_PHASE_UP, VELLUM_REQUEST_COPY, last_frame,
    start_from_config, vellum_client_pointer,
};
use vellum_client::multiplayer::connect::{Connector, connect_this_thread_with};

use crate::installed_modes::modes;

/// How long one wait for something on screen may take before the test fails, which only a
/// hang reaches.
pub(crate) const WAIT: Duration = Duration::from_secs(60);

pub(crate) struct TestApp {
    pub(super) app: *mut VellumClient,
    now: u64,
    woke: Receiver<u64>,
    // Kept boxed at a stable address for the wake callback until `vellum_client_close` runs.
    _sender: Box<Sender<u64>>,
}

#[allow(unsafe_code)]
impl TestApp {
    pub(crate) fn start(connector: Connector, dir: &Path) -> Self {
        Self::start_with_handoff(connector, dir, &[])
    }

    /// An app that installs `modes` in place of the usual test modes.
    pub(super) fn start_assembled(
        connector: Connector,
        dir: &Path,
        handoff: &[u8],
        modes: AppModes,
    ) -> Self {
        connect_this_thread_with(connector);
        Self::open(dir, None, handoff, modes)
    }

    pub(crate) fn start_with_handoff(connector: Connector, dir: &Path, handoff: &[u8]) -> Self {
        connect_this_thread_with(connector);
        Self::open(dir, None, handoff, modes())
    }

    pub(super) fn replay(dir: &Path, name: &str) -> Self {
        fixture::write(name, &dir.join(format!("{name}.json"))).expect("the recording writes");
        let name = CString::new(name).expect("no NUL in recording name");
        Self::open(dir, Some(&name), &[], modes())
    }

    fn open(dir: &Path, recording: Option<&CStr>, handoff: &[u8], modes: AppModes) -> Self {
        let path = CString::new(dir.to_string_lossy().as_bytes()).expect("no NUL in data path");
        let (sender, woke) = channel::<u64>();
        let sender = Box::new(sender);
        let context = std::ptr::from_ref(&*sender).cast_mut().cast();
        let config = VellumConfig {
            fixture: recording.map_or(std::ptr::null(), CStr::as_ptr),
            mode: if recording.is_some() {
                VELLUM_MODE_MOBILE
            } else {
                VELLUM_MODE_COMPUTER
            },
            native_text_entry: 1,
            handoff: handoff.as_ptr(),
            handoff_len: u32::try_from(handoff.len()).expect("the handoff is small"),
            wake: Some(woken),
            context,
            ..replay_config(&path)
        };
        vellum_client::ffi::disable_updater_for_test();
        // SAFETY: `config` and its strings live for the call, and `sender` stays boxed on the
        // heap until after `vellum_client_close` in `Drop`.
        let app = unsafe {
            start_from_config(
                modes,
                &raw const config,
                std::ptr::null(),
                false,
                false,
                None,
            )
        };
        assert!(!app.is_null(), "the test app failed to start");
        let mut this = Self {
            app,
            now: 1_000_000_000,
            woke,
            _sender: sender,
        };
        if recording.is_none() {
            this.woke
                .recv_timeout(WAIT)
                .expect("the start screen's first view wakes the host");
        }
        // SAFETY: `app` is live on this thread.
        unsafe {
            assert_eq!(
                vellum_client_offscreen(this.app, 1280, 720),
                VELLUM_STATUS_OK
            );
        }
        this.frame();
        this
    }

    pub(super) fn frame(&mut self) -> bool {
        self.now += 100_000_000;
        // SAFETY: `app` is live on this thread.
        let wake = unsafe { vellum_client_frame(self.app, self.now) };
        wake.kind != VELLUM_WAKE_NEVER
    }

    pub(crate) fn shows(&self, name: &str) -> bool {
        // SAFETY: `app` is live on this thread.
        unsafe { shows(self.app, name) }
    }

    pub(crate) fn wait_for(&mut self, description: &str, mut predicate: impl FnMut(&Self) -> bool) {
        let deadline = Instant::now() + WAIT;
        loop {
            let scheduled = self.frame();
            if predicate(self) {
                return;
            }
            assert!(
                Instant::now() < deadline,
                "timed out waiting for {description}: {:?}",
                self.names()
            );
            // Advance the simulated display clock for scheduled frames. When the host would
            // pause, only an input from another thread can change what the client shows.
            if scheduled {
                // An animation asks for frames: let the threads that bring the event run.
                let _ = self.woke.recv_timeout(Duration::from_millis(1));
            } else {
                self.woke
                    .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                    .unwrap_or_else(|error| {
                        panic!("waiting for {description}: {error}: {:?}", self.names())
                    });
            }
        }
    }

    /// Whether the table is on screen.
    pub(crate) fn at_table(&self) -> bool {
        self.shows("your orb")
    }

    /// Whether a button named `name` is shown and enabled.
    pub(crate) fn can_press(&self, name: &str) -> bool {
        // SAFETY: `app` is live on this thread.
        let frame = unsafe { last_frame(self.app) }.expect("frame rendered");
        (frame.resolved.iter())
            .any(|each| frame.name(each.name) == name && !each.state.has(StateBits::DISABLED))
    }

    /// Types `text` into the focused field.
    pub(super) fn type_text(&mut self, text: &str) {
        let text = CString::new(text).expect("no NUL in the text");
        // SAFETY: `app` is live on this thread and `text` lives for the call.
        let status = unsafe { vellum_client_text_insert(self.app, text.as_ptr()) };
        assert_eq!(status, VELLUM_STATUS_OK);
        self.frame();
    }

    /// Draws a frame and presses the primary button, if one is enabled, as `pair.rs`'s
    /// `Policy::First` takes the first candidate: it keeps the opening hand, attacks with
    /// everything and otherwise passes. While the primary button waits for a pick, as at a
    /// cleanup discard, it presses the next card instead. Returns whether it pressed the
    /// primary button.
    pub(super) fn answer(&mut self, next: &mut usize) -> bool {
        self.frame();
        // SAFETY: `app` is live on this thread.
        let frame = unsafe { last_frame(self.app) }.expect("frame rendered");
        let element = |index: u32| &frame.resolved[index as usize];
        let enabled = |index: u32| !element(index).state.has(StateBits::DISABLED);
        let primary = pressable(&frame)
            .find(|&index| element(index).state.has(StateBits::PRIMARY) && enabled(index));
        // A disabled button is not listed as pressable, so look at every element for the
        // pick's `Submit 0`.
        let picking = self.shows("Submit 0");
        let index = primary.or_else(|| {
            let cards: Vec<u32> = pressable(&frame)
                .filter(|&index| enabled(index) && element(index).role == Role::Card)
                .collect();
            if !picking || cards.is_empty() {
                return None;
            }
            *next += 1;
            cards.get(*next % cards.len()).copied()
        });
        let Some(at) = index.and_then(|index| press_point(&frame, index)) else {
            return false;
        };
        self.click_point(at.x, at.y);
        primary.is_some()
    }

    /// The names of the last frame's elements, for a failure to say what was on screen.
    pub(crate) fn names(&self) -> Vec<String> {
        // SAFETY: `app` is live on this thread.
        let frame = unsafe { last_frame(self.app) }.expect("frame rendered");
        (frame.resolved.iter())
            .map(|each| frame.name(each.name).to_owned())
            .filter(|name| !name.is_empty())
            .collect()
    }

    pub(crate) fn close(self, dir: &Path) {
        let dirs = vellum_shell::Dirs::new(dir, dir.join("logs"), vellum_shell::Profile::current());
        // The restart reads the first quit marker but can leave it in place.
        let marker = dirs.quit_marker();
        if marker.exists() {
            std::fs::remove_file(&marker).expect("remove the previous quit marker");
        }
        drop(self);
        assert!(marker.exists(), "the desktop client exited cleanly");
    }

    fn pointer(&mut self, kind: u32, phase: u32, x: f32, y: f32) {
        // SAFETY: `app` is live on this thread.
        unsafe {
            vellum_client_pointer(
                self.app,
                VellumPointer {
                    kind,
                    button: VELLUM_BUTTON_PRIMARY,
                    phase,
                    x,
                    y,
                    ..VellumPointer::default()
                },
            );
        }
    }

    pub(super) fn click_point(&mut self, x: f32, y: f32) {
        for phase in [VELLUM_PHASE_DOWN, VELLUM_PHASE_UP] {
            self.pointer(VELLUM_POINTER_MOUSE, phase, x, y);
        }
        self.frame();
    }

    pub(super) fn drag_copy(&mut self, pile: &str, card: &str, destination: &str, kind: u32) {
        use vellum_client::ffi::VELLUM_PHASE_MOVE;

        // SAFETY: the app is live and the frame is only read before sending input.
        let visible = unsafe { last_frame(self.app) }.unwrap();
        let target = visible
            .resolved
            .iter()
            .find(|e| visible.name(e.name) == destination)
            .unwrap_or_else(|| panic!("no {destination:?} in {:?}", self.names()));
        let source = visible
            .resolved
            .iter()
            .position(|e| visible.name(e.name) == pile)
            .expect("the source pile is visible") as u32;
        let from = pressable(&visible)
            .filter(|&index| {
                visible.name(visible.resolved[index as usize].name) == card
                    && kit_scene::hit::is_within(&visible, index, source)
            })
            .find_map(|index| press_point(&visible, index))
            .unwrap_or_else(|| panic!("no reachable {card:?} in {pile:?}"));
        let from = (from.x, from.y);
        let to = (target.corners[0] + target.corners[2]) * 0.5;
        let to = (to.x, to.y);
        for (phase, (x, y)) in [
            (VELLUM_PHASE_DOWN, from),
            (VELLUM_PHASE_MOVE, to),
            (VELLUM_PHASE_UP, to),
        ] {
            self.pointer(kind, phase, x, y);
            self.frame();
            if phase == VELLUM_PHASE_DOWN && kind == vellum_client::ffi::VELLUM_POINTER_TOUCH {
                // Let the pickup delay elapse in a scrollable column.
                self.frame();
                self.frame();
                assert!(self.shows("inspected copy"));
            }
            if phase == VELLUM_PHASE_MOVE {
                assert!(
                    self.shows("carried copy"),
                    "did not pick up {card:?} from {pile:?}"
                );
            }
        }
    }

    pub(crate) fn click(&mut self, name: &str) {
        // SAFETY: `app` is live on this thread.
        let visible = unsafe { last_frame(self.app) }.expect("frame rendered");
        let named = || (visible.resolved.iter()).filter(|each| visible.name(each.name) == name);
        // The caption of a field can have the same name as its button.
        let element = named()
            .find(|each| each.role == Role::Button)
            .or_else(|| named().next())
            .unwrap_or_else(|| panic!("no visible element named {name:?}"));
        let at = (element.corners[0] + element.corners[2]) * 0.5;
        self.click_point(at.x, at.y);
    }

    pub(crate) fn click_in(&mut self, parent_name: &str, child_name: &str) {
        let (x, y) = self.point_in(parent_name, child_name);
        self.click_point(x, y);
    }

    fn point_in(&self, parent_name: &str, child_name: &str) -> (f32, f32) {
        // SAFETY: `app` is live on this thread.
        let visible = unsafe { last_frame(self.app) }.expect("frame rendered");
        let parent = visible
            .resolved
            .iter()
            .find(|each| visible.name(each.name) == parent_name)
            .unwrap_or_else(|| panic!("no visible container named {parent_name:?}"));
        let min_x = parent.corners[0].x.min(parent.corners[2].x);
        let max_x = parent.corners[0].x.max(parent.corners[2].x);
        let min_y = parent.corners[0].y.min(parent.corners[2].y);
        let max_y = parent.corners[0].y.max(parent.corners[2].y);
        let child = visible
            .resolved
            .iter()
            .find(|each| {
                if visible.name(each.name) != child_name {
                    return false;
                }
                let center = (each.corners[0] + each.corners[2]) * 0.5;
                center.x >= min_x && center.x <= max_x && center.y >= min_y && center.y <= max_y
            })
            .unwrap_or_else(|| {
                panic!("no visible element named {child_name:?} inside {parent_name:?}")
            });
        let at = (child.corners[0] + child.corners[2]) * 0.5;
        (at.x, at.y)
    }

    pub(super) fn copy_invite(&mut self) -> String {
        self.click("Copy invite link");
        // SAFETY: `app` is live on this thread.
        let copied = unsafe {
            requests(self.app, |req| {
                (req.kind == VELLUM_REQUEST_COPY && !req.text.is_null())
                    .then(|| CStr::from_ptr(req.text).to_str().unwrap().to_owned())
            })
        };
        copied
            .into_iter()
            .flatten()
            .next()
            .expect("Copy invite link emits VELLUM_REQUEST_COPY")
    }

    pub(super) fn open_invite(&mut self, invite: &str) {
        let code = CString::new(invite).expect("no NUL in invite");
        // SAFETY: `app` is live on this thread and `code` lives for the call.
        let status = unsafe { vellum_client_invite(self.app, code.as_ptr()) };
        assert_eq!(status, VELLUM_STATUS_OK);
        self.frame();
    }
}

#[allow(unsafe_code)]
impl Drop for TestApp {
    fn drop(&mut self) {
        // SAFETY: `app` came from `vellum_client_new` and is closed once here before `_sender`
        // drops.
        unsafe { vellum_client_close(self.app) };
    }
}
