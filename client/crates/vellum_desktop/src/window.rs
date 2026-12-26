//! The window and its event loop: opens the window as the developer host's `open` does
//! (`vellum_host/src/winit_host/mod.rs`), starts the library's client on it, sends it the
//! window's events, asks it for frames when it wants them, and carries out its requests.

use std::path::PathBuf;
use std::sync::Mutex;
use vellum_update::Layout;
use winit::application::ApplicationHandler;
use winit::event::{ElementState, KeyEvent, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};

use crate::client::{Client, Libraries, Start};
use crate::display::{Display, DisplayWatch, refresh_hz};
use crate::events::{Event, Translator, is_fullscreen_key};
use crate::ffi::{Api, VELLUM_LOW_MEMORY, VELLUM_RESUMED, VELLUM_SUSPENDED};
use crate::focus::Focus;
use crate::frames::{Clock, Plan, plan};
use crate::gamepad::Gamepad;
use crate::guard::use_version_for_launch;
use crate::invite;
use crate::library::Validator;
use crate::pacer::{Due, RedrawPacer};
use crate::requests::{Clipboard, Outcome, carry_out};
use crate::swap::{Kind, Swapper, Version, live::Live};
use crate::wake::WakeCell;
use crate::window_settings::{self, Settings};

mod attachment;
pub use crate::events::UserEvent;
use attachment::attach;

/// How the window's event loop ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    Quit,
    /// The player confirmed removal. Release the client and instance lock first.
    Uninstall,
}

/// What the window's client is started with.
pub struct Launch {
    pub api: Api,
    pub validator: Validator,
    pub data_dir: PathBuf,
    /// The version `api` was loaded from.
    pub version: Version,
    pub seed: Option<crate::library::SeedAnchor>,
    pub fixture: Option<String>,
    pub channel: Option<String>,
    /// Recovery reason to pass on initial client startup, if any.
    pub recovery_reason: Option<String>,
    /// The launch log entry to mark at a clean exit, when the launch guard chose the version.
    pub guarded: Option<(crate::guard::Files, u64)>,
}

/// What the library draws into: the view's `CAMetalLayer` on macOS, and the window itself
/// elsewhere.
#[cfg(target_os = "macos")]
type Layer = crate::macos::Surface;
#[cfg(not(target_os = "macos"))]
type Layer = ();

/// Opens the window and runs until it closes, the library asks to quit, or the player confirms
/// an in-app uninstall.
pub fn run(event_loop: EventLoop<UserEvent>, launch: Launch) -> Result<Exit, String> {
    let proxy = event_loop.create_proxy();
    invite::set_waker({
        let proxy = Mutex::new(proxy.clone());
        move || {
            if let Ok(proxy) = proxy.lock() {
                let _ = proxy.send_event(UserEvent::Invite);
            }
        }
    });
    let wake = WakeCell::leak({
        let proxy = Mutex::new(proxy.clone());
        move || {
            if let Ok(proxy) = proxy.lock() {
                // The event loop has ended if this fails, and then no frame is wanted.
                let _ = proxy.send_event(UserEvent::Wake);
            }
        }
    });
    let swapper = Swapper::new(
        Layout::running(&launch.data_dir),
        launch.version.clone(),
        launch.seed.clone(),
    );
    let mut app = App {
        swapper: Live::new(swapper),
        launch,
        wake,
        proxy,
        clock: Clock::start(),
        running: None,
        error: None,
        uninstall: false,
    };
    // On macOS, winit's run-loop observers and its `sendEvent:` override stay installed after
    // the event loop is dropped, and they look up the application delegate and panic state
    // that dropping it frees. The error alert `main` shows after a failed start runs AppKit's
    // run loop again, and those callbacks then panicked inside Objective-C and aborted the
    // process before the alert appeared. Keeping the event loop for the rest of the process
    // keeps both alive; with no handler set, winit's callbacks do nothing.
    #[cfg(target_os = "macos")]
    let ran = {
        use winit::platform::run_on_demand::EventLoopExtRunOnDemand;
        let mut event_loop = event_loop;
        let ran = event_loop.run_app_on_demand(&mut app);
        std::mem::forget(event_loop);
        ran
    };
    #[cfg(not(target_os = "macos"))]
    let ran = event_loop.run_app(&mut app);
    ran.map_err(|error| format!("the event loop failed: {error}"))?;
    let exit = if app.uninstall {
        Exit::Uninstall
    } else {
        Exit::Quit
    };
    app.error.map_or(Ok(exit), Err)
}

struct App {
    launch: Launch,
    swapper: Live,
    wake: &'static WakeCell,
    proxy: EventLoopProxy<UserEvent>,
    clock: Clock,
    running: Option<Running>,
    error: Option<String>,
    uninstall: bool,
}

/// How frames are paced: a display link on macOS, winit's redraw requests elsewhere.
enum Ticks {
    #[cfg(target_os = "macos")]
    Link(crate::macos::DisplayLink),
    Redraw(RedrawPacer),
}

/// The open window and its client. The client is the first field, so it closes before the
/// surface it draws into is dropped.
struct Running {
    client: Client,
    ticks: Ticks,
    surface: Layer,
    window: Window,
    translator: Translator,
    clipboard: Clipboard,
    settings: Settings,
    display: DisplayWatch,
    focus: Focus,
    gamepad: Gamepad,
    #[cfg(target_os = "macos")]
    _motion_observer: Option<crate::macos_motion::MotionObserver>,
    #[cfg(target_os = "macos")]
    _uninstall_menu: Option<crate::macos_uninstall::UninstallMenu>,
    motion: Option<bool>,
    /// The rate the ticks ask the display for.
    hz: f32,
    /// When a paused client wants its next frame.
    timer: Option<u64>,
}

impl App {
    fn open(&mut self, event_loop: &ActiveEventLoop) -> Result<Running, String> {
        let initial_hz = refresh_hz(event_loop.primary_monitor());
        let launch = &self.launch;
        let mut client = Client::start(
            &launch.api,
            &Start {
                windowed: true,
                data_dir: &launch.data_dir,
                version_dir: launch.version.located.version_dir.as_deref(),
                fixture: launch.fixture.as_deref(),
                display_hz: initial_hz,
                wake: self.wake,
                handoff: None,
                channel: launch.channel.as_deref(),
                recovery_reason: launch.recovery_reason.as_deref(),
            },
        )?;
        let desired = client.window_settings();
        let initial_size = window_settings::initial_size(event_loop, desired);
        let window = event_loop
            .create_window(window_settings::attributes(initial_size))
            .map_err(|error| format!("no window: {error}"))?;
        if let Some(settings) = desired {
            window_settings::set_fullscreen(&window, settings.fullscreen);
        }
        let display = Display::read(&window);
        client.display_hz(display.hz);
        let focused = window.has_focus();
        let pad_proxy = self.proxy.clone();
        let gamepad = Gamepad::start(
            move |event| pad_proxy.send_event(UserEvent::Pad(event)).is_ok(),
            client.pad_tuning(),
            focused,
        );
        let motion = vellum_preferences::reduce_motion();
        // The first reading of the Linux preference arrives as `UserEvent::ReduceMotion`.
        #[cfg(target_os = "linux")]
        crate::linux_motion::refresh(&self.proxy);
        if let Some(reduced) = motion {
            client.reduce_motion(reduced);
        }
        #[cfg_attr(not(target_os = "macos"), expect(unused_mut, reason = "macOS samples"))]
        let mut translator = Translator::new(window.inner_size(), window.scale_factor());
        #[cfg(target_os = "macos")]
        let (surface, ticks) = {
            let surface = crate::macos::Surface::new(&window).ok_or("the window has no view")?;
            if crate::macos::pointer_now(&window).is_some() {
                translator.sample_while_held();
            }
            let proxy = self.proxy.clone();
            let link = crate::macos::DisplayLink::new(&surface, display.hz, move || {
                let _ = proxy.send_event(UserEvent::Tick);
            });
            (
                surface,
                link.map_or_else(|| Ticks::Redraw(RedrawPacer::new(display.hz)), Ticks::Link),
            )
        };
        #[cfg(not(target_os = "macos"))]
        let (surface, ticks) = ((), Ticks::Redraw(RedrawPacer::new(display.hz)));
        let mut running = Running {
            client,
            ticks,
            surface,
            settings: Settings::new(desired, initial_size),
            display: DisplayWatch::new(display),
            focus: Focus::new(focused),
            gamepad,
            #[cfg(target_os = "macos")]
            _motion_observer: crate::macos_motion::MotionObserver::new(self.proxy.clone()),
            #[cfg(target_os = "macos")]
            _uninstall_menu: crate::macos_uninstall::UninstallMenu::install(self.proxy.clone()),
            motion,
            window,
            translator,
            clipboard: Clipboard::default(),
            hz: display.hz,
            timer: None,
        };
        attach(
            &mut running.client,
            &running.window,
            &running.translator,
            &running.surface,
        )?;
        running.client.lifecycle(running.focus.lifecycle());
        running.deliver_invites();
        Ok(running)
    }

    /// Asks the client for a frame, carries out its requests and schedules the next frame. A
    /// swap the client asks for runs after its requests are drained, between frames.
    fn frame(&mut self, event_loop: &ActiveEventLoop) {
        let now = self.clock.now();
        let Some(running) = &mut self.running else {
            return;
        };
        let (launch, wake_cell, swapper) = (&mut self.launch, self.wake, &mut self.swapper);
        match &mut running.ticks {
            Ticks::Redraw(pacer) => pacer.record_tick(now),
            #[cfg(target_os = "macos")]
            Ticks::Link(_) => {}
        }
        let generation = wake_cell.generation();
        #[cfg(target_os = "macos")]
        running.surface.text.flush(&mut running.client);
        running.sample_pointer();
        let fullscreen = window_settings::is_fullscreen(&running.window);
        let (wake, drawn) = running.client.frame(now, fullscreen);
        // The trial is timed from when frames reached the screen, so it reads the clock again
        // after the frame call rather than using the tick's time.
        let drawn_at = self.clock.now();
        let mut result = running.swap(launch, wake_cell, |libraries, client| {
            swapper.after_frame(libraries, client, drawn.then_some(drawn_at))
        });
        let mut asked = None;
        while result.is_ok()
            && !event_loop.exiting()
            && let Some(request) = running.client.next_request()
        {
            #[cfg(target_os = "macos")]
            if running.client.native_text_entry
                && running.surface.text.handle(&request, &self.proxy)
            {
                continue;
            }
            match carry_out(Some(&running.window), &mut running.clipboard, request) {
                Outcome::Done => {}
                Outcome::Paste(text) => running.client.paste(&text),
                Outcome::Quit => event_loop.exit(),
                Outcome::Uninstall => {
                    self.uninstall = true;
                    event_loop.exit();
                }
                Outcome::Swap(commit) => {
                    asked.get_or_insert(Kind::Swap(commit));
                }
                Outcome::Reload(reason) => asked = Some(Kind::Reload(reason)),
                Outcome::UseVersion(t) => {
                    use_version_for_launch(&mut launch.guarded, launch.seed.as_ref(), &t);
                }
            }
        }
        if result.is_ok() && !event_loop.exiting() {
            let size = running.translator.size();
            let scale = running.translator.scale() as f32;
            result = running.swap(launch, wake_cell, |libraries, client| {
                swapper.between(
                    libraries,
                    client,
                    asked,
                    now,
                    (size.width.max(1), size.height.max(1)),
                    scale,
                )?;
                swapper.present(libraries, client, self.clock, fullscreen)
            });
        }
        if let Err(error) = result {
            // No client runs: close the window rather than send events to none.
            self.error = Some(error);
            self.running = None;
            event_loop.exit();
            return;
        }
        if running.client.failed() {
            self.error = Some("the library failed; its error log says why".into());
            event_loop.exit();
            return;
        }
        if wake_cell.generation() != generation {
            // A different client now owns the surface. Its first frame supplies its own wake
            // and rate, including any new limit.
            running.gamepad.set_tuning(running.client.pad_tuning());
            running.resume();
            return;
        }
        if let Some(settings) = running.client.window_settings() {
            running.settings.follow(&running.window, settings);
        }
        running.set_rate(wake.hz);
        if window_settings::is_fullscreen(&running.window) != fullscreen {
            running.resume();
            return;
        }
        // A version on trial is asked for frames throughout, so that its trial measures drawing.
        let plan = if self.swapper.ticking() {
            Plan::Run
        } else {
            plan(wake, now, running.hz)
        };
        match plan {
            Plan::Run => running.set_ticking(true),
            Plan::Pause => running.set_ticking(false),
            Plan::PauseUntil(at) => {
                running.set_ticking(false);
                running.timer = Some(at);
            }
        }
    }
}

type Attachment<'a> = &'a mut dyn FnMut(&mut Client) -> Result<(), String>;

impl Running {
    /// Runs `f` with the swap's calls on this window and its client.
    fn swap<R>(
        &mut self,
        launch: &Launch,
        wake: &'static WakeCell,
        f: impl FnOnce(&mut Libraries<'_, Attachment<'_>>, &mut Client) -> R,
    ) -> R {
        let Running {
            client,
            window,
            translator,
            surface,
            motion,
            focus,
            display,
            ..
        } = self;
        let display_hz = display.display().hz;
        let focused = focus.lifecycle();
        let motion = *motion;
        let mut libraries: Libraries<'_, Attachment<'_>> = Libraries {
            windowed: true,
            validator: &launch.validator,
            data_dir: &launch.data_dir,
            fixture: launch.fixture.as_deref(),
            display_hz,
            wake,
            channel: launch.channel.as_deref(),
            attach: &mut |client: &mut Client| {
                client.display_hz(display_hz);
                if let Some(reduced) = motion {
                    client.reduce_motion(reduced);
                }
                attach(client, window, translator, surface)?;
                client.lifecycle(focused);
                Ok(())
            },
        };
        #[cfg(target_os = "macos")]
        let generation = wake.generation();
        let result = f(&mut libraries, client);
        #[cfg(target_os = "macos")]
        if generation != wake.generation() {
            surface.text.end();
        }
        result
    }

    /// Tells the library about each `vellum://` link queued since the last call.
    fn deliver_invites(&mut self) {
        for link in invite::take() {
            self.client.send(Event::Invite(link));
        }
        self.resume();
    }

    /// Starts the ticks again: after an input, a wake or the timer.
    fn resume(&mut self) {
        self.timer = None;
        self.set_ticking(true);
    }

    fn set_ticking(&mut self, on: bool) {
        match &mut self.ticks {
            #[cfg(target_os = "macos")]
            Ticks::Link(link) => link.set_running(on),
            Ticks::Redraw(pacer) => pacer.set_running(on),
        }
    }

    fn set_rate(&mut self, hz: f32) {
        if !hz.is_finite() || hz < 1.0 || (hz - self.hz).abs() <= 0.01 {
            return;
        }
        self.hz = hz;
        match &mut self.ticks {
            #[cfg(target_os = "macos")]
            Ticks::Link(link) => link.set_rate(hz),
            Ticks::Redraw(pacer) => pacer.set_rate(hz),
        }
    }

    fn focus_changed(&mut self, focused: bool) {
        // winit does not expose Windows' settings-change broadcast.
        #[cfg(windows)]
        if focused && let Some(reduced) = vellum_preferences::reduce_motion() {
            self.reduce_motion(reduced);
        }
        self.gamepad.set_focused(focused);
        let change = self.focus.change(focused);
        // Cancel pending presses before the synthetic releases reach the client.
        self.client.lifecycle(change.lifecycle);
        for key in change.keys {
            self.client.send(Event::Key(key));
        }
        for key in change.key_codes {
            self.client.send(Event::KeyCode(key));
        }
        for event in change.pad {
            self.client.pad(event);
        }
    }

    #[cfg(any(windows, target_os = "macos", target_os = "linux"))]
    fn reduce_motion(&mut self, reduced: bool) {
        self.motion = Some(reduced);
        self.client.reduce_motion(reduced);
    }

    fn attach(&mut self) -> Result<(), String> {
        attach(
            &mut self.client,
            &self.window,
            &self.translator,
            &self.surface,
        )
    }

    /// While a mouse button is held, tells the client where the pointer is now, as the system
    /// has it: before each frame, so the frame draws a dragged card under the cursor, and on
    /// each move event.
    #[cfg_attr(
        not(target_os = "macos"),
        expect(clippy::unused_self, reason = "macOS only")
    )]
    fn sample_pointer(&mut self) {
        #[cfg(target_os = "macos")]
        if let Some((position, down)) = crate::macos::pointer_now(&self.window)
            && let Some(event) = self.translator.sampled(position, down)
        {
            // Stamped as read, so the frame log tells a pointer that stood still from moves the
            // app took late.
            self.client
                .send_aged(event, Some(std::time::Duration::ZERO));
        }
    }
}

/// How long ago the operating system stamped the mouse or key event behind `event`, where the
/// host can learn it: on macOS, for a pointer move or button, a scroll, a trackpad pinch or
/// rotation, and a key going down or up.
fn event_age(event: &WindowEvent) -> Option<std::time::Duration> {
    if !matches!(
        event,
        WindowEvent::CursorMoved { .. }
            | WindowEvent::MouseInput { .. }
            | WindowEvent::KeyboardInput { .. }
            | WindowEvent::MouseWheel { .. }
            | WindowEvent::PinchGesture { .. }
            | WindowEvent::RotationGesture { .. }
    ) {
        return None;
    }
    #[cfg(target_os = "macos")]
    {
        crate::macos::event_age()
    }
    #[cfg(not(target_os = "macos"))]
    {
        None
    }
}

impl ApplicationHandler<UserEvent> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if let Some(running) = &mut self.running {
            running.client.lifecycle(VELLUM_RESUMED);
            running.resume();
            return;
        }
        match self.open(event_loop) {
            Ok(running) => self.running = Some(running),
            Err(error) => {
                self.error = Some(error);
                event_loop.exit();
            }
        }
    }

    fn suspended(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(running) = &mut self.running {
            running.client.lifecycle(VELLUM_SUSPENDED);
        }
    }

    fn memory_warning(&mut self, _event_loop: &ActiveEventLoop) {
        if let Some(running) = &mut self.running {
            running.client.lifecycle(VELLUM_LOW_MEMORY);
            running.resume();
        }
    }

    /// winit calls this as the event loop ends, and on macOS from `applicationWillTerminate:`
    /// after Cmd+Q, after which the process ends without `run_app` returning. Closing the
    /// client here (`vellum_client_close`) writes its frame log, sends its waiting analytics
    /// and removes the telemetry marker that would otherwise report this quit as a crash.
    ///
    /// An exit without an error is clean, and is recorded here rather than in `main`, which
    /// Cmd+Q never returns to: otherwise a version on trial would be marked bad at the next
    /// launch, as if it had crashed.
    fn exiting(&mut self, _event_loop: &ActiveEventLoop) {
        self.swapper.finish();
        self.running = None;
        if self.error.is_none()
            && let Some((files, started_ms)) = &mut self.launch.guarded
            && let Err(error) =
                crate::guard::clean_exit(files, *started_ms, self.swapper.swapper.trial_commit())
        {
            eprintln!("guard: the clean exit could not be recorded: {error}");
        }
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: UserEvent) {
        match event {
            UserEvent::Tick => self.frame(event_loop),
            UserEvent::Pad(event) => {
                if let Some(running) = &mut self.running
                    && running.focus.accept(event)
                {
                    running.client.pad(event);
                    running.resume();
                }
            }
            #[cfg(any(target_os = "macos", target_os = "linux"))]
            UserEvent::ReduceMotion(reduced) => {
                if let Some(running) = &mut self.running {
                    running.reduce_motion(reduced);
                    running.resume();
                }
            }
            #[cfg(target_os = "macos")]
            UserEvent::Uninstall => {
                if crate::macos_uninstall::confirm() {
                    self.uninstall = true;
                    // Skip clean-exit recording so `exiting` does not recreate `update/launches.json`.
                    self.launch.guarded = None;
                    self.running = None;
                    event_loop.exit();
                }
            }
            UserEvent::Invite => {
                if let Some(running) = &mut self.running {
                    running.deliver_invites();
                }
            }
            UserEvent::Wake => {
                if let Some(running) = &mut self.running {
                    running.resume();
                }
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        if matches!(event, WindowEvent::RedrawRequested) {
            if let Some(Running {
                ticks: Ticks::Redraw(pacer),
                ..
            }) = &self.running
                && !matches!(pacer.due(self.clock.now()), Due::At(_))
            {
                self.frame(event_loop);
            }
            return;
        }
        let Some(running) = &mut self.running else {
            return;
        };
        // A click outside the control can change fields. Deliver any pending edit first.
        #[cfg(target_os = "macos")]
        running.surface.text.flush(&mut running.client);
        let display = running.display.follow(&event, &running.window);
        let mut surface_changed = false;
        if let Some(display) = display {
            running.client.display_hz(display.hz);
            if running.translator.scale().to_bits() != display.scale.to_bits() {
                running
                    .translator
                    .update_surface(running.window.inner_size(), display.scale);
                surface_changed = true;
            }
        }
        if let WindowEvent::Resized(size) = event {
            running
                .settings
                .resized(&running.window, size, self.clock.now());
        }
        let events: Vec<Event> = match &event {
            WindowEvent::CloseRequested => {
                event_loop.exit();
                return;
            }
            // winit releases held keys before it reports the focus lost; `focus_changed`
            // releases them after.
            WindowEvent::KeyboardInput { .. } if synthetic_release(&event) => Vec::new(),
            WindowEvent::KeyboardInput { event: key, .. } => {
                let KeyEvent {
                    physical_key,
                    state,
                    repeat,
                    text,
                    ..
                } = key;
                if is_fullscreen_key(*physical_key, running.translator.modifiers()) {
                    if *state == ElementState::Pressed && !repeat {
                        let fullscreen = running.settings.toggle(&running.window);
                        running.client.fullscreen(fullscreen);
                        running.resume();
                    }
                    return;
                }
                let key =
                    running
                        .client
                        .key_event(&running.translator, *physical_key, *state, *repeat);
                let typed = running.translator.typed(text.as_deref(), *state);
                key.into_iter().chain(typed).collect()
            }
            _ => running
                .translator
                .window_event(&event)
                .into_iter()
                .collect(),
        };
        let moved = matches!(event, WindowEvent::CursorMoved { .. });
        if events.is_empty() && !moved && display.is_none() {
            return;
        }
        let age = event_age(&event);
        for event in events {
            match event {
                Event::Surface => surface_changed = true,
                Event::Focused(focused) => {
                    running.focus_changed(focused);
                    // winit does not expose GNOME's settings either; the answer arrives as
                    // `UserEvent::ReduceMotion`.
                    #[cfg(target_os = "linux")]
                    if focused {
                        crate::linux_motion::refresh(&self.proxy);
                    }
                }
                Event::Key(key) => {
                    running.focus.note_key(key);
                    running.client.send_aged(Event::Key(key), age);
                }
                Event::KeyCode(key) => {
                    running.focus.note_key_code(key);
                    running.client.send_aged(Event::KeyCode(key), age);
                }
                event => running.client.send_aged(event, age),
            }
        }
        if surface_changed && let Err(error) = running.attach() {
            eprintln!("{error}");
        }
        if moved {
            running.sample_pointer();
        }
        running.resume();
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let now = self.clock.now();
        let Some(running) = &mut self.running else {
            return;
        };
        if let Some(size) = running.settings.settled(now) {
            running.client.window_size(size);
            running.resume();
        }
        if running.timer.is_some_and(|at| at <= now) {
            running.resume();
        }
        let redraw = match &running.ticks {
            Ticks::Redraw(pacer) => match pacer.due(now) {
                Due::Now => {
                    running.window.request_redraw();
                    None
                }
                Due::At(at) => Some(at),
                Due::Idle => None,
            },
            #[cfg(target_os = "macos")]
            Ticks::Link(_) => None,
        };
        let flow = [running.timer, running.settings.due(), redraw]
            .into_iter()
            .flatten()
            .min()
            .map_or(ControlFlow::Wait, |at| {
                ControlFlow::WaitUntil(self.clock.instant(at))
            });
        event_loop.set_control_flow(flow);
    }
}

fn synthetic_release(event: &WindowEvent) -> bool {
    matches!(event, WindowEvent::KeyboardInput { event, is_synthetic: true, .. }
        if event.state == ElementState::Released)
}
