//! The Linux installer and thin desktop host share one software window. The
//! download thread publishes only its latest progress so a fast connection
//! cannot queue thousands of stale frames ahead of a Cancel click.

use std::num::NonZeroU32;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use arboard::Clipboard;
use softbuffer::{Context, Surface};
use vellum_update::{BootstrapConfig, BootstrapError, fetch::Ureq};
use winit::application::ApplicationHandler;
use winit::dpi::LogicalSize;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, ModifiersState, NamedKey};
use winit::platform::run_on_demand::EventLoopExtRunOnDemand;
use winit::window::{Window, WindowId};

use crate::preflight;
pub use draw::window_icon;
use draw::{Assets, Canvas};
pub(super) use screen::Location;
use screen::{Action, HEIGHT, Screen, Status, WIDTH};
use vellum_update::setup::Progress;

mod browse;
mod draw;
mod screen;
#[cfg(test)]
mod tests;

type Result<R> = std::result::Result<R, BootstrapError>;
type Work<R> =
    dyn FnOnce(Option<PathBuf>, &AtomicBool, &mut dyn FnMut(Progress)) -> Result<R> + Send;

/// Bootstrap a thin install on the game host's event loop. All installer
/// windows and surfaces are dropped before the host starts the game.
pub fn bootstrap<T: 'static>(
    events: &mut EventLoop<T>,
    config: BootstrapConfig,
    http: Ureq,
) -> Result<String> {
    run(events, None, move |_, cancel, report| {
        vellum_update::bootstrap(&config, &http, cancel, &mut |stage| {
            report(Progress::Game(stage));
        })
    })
}

pub(super) fn run<T: 'static, R: Send + 'static>(
    events: &mut EventLoop<T>,
    location: Option<Location>,
    work: impl FnOnce(Option<PathBuf>, &AtomicBool, &mut dyn FnMut(Progress)) -> Result<R>
    + Send
    + 'static,
) -> Result<R> {
    let screen = location.map_or(Screen::Download(Progress::Checking), Screen::Welcome);
    let mut app = App {
        screen,
        work: Some(Box::new(work)),
        worker: None,
        picker: None,
        outcome: None,
        progress: Arc::new(Mutex::new(Progress::Checking)),
        cancel: Arc::default(),
        view: None,
        clipboard: None,
        modifiers: ModifiersState::empty(),
        pointer: None,
        hover: None,
        notice: "",
        bar: 0.0,
        start: Instant::now(),
        next: Instant::now(),
    };
    let result = events.run_app_on_demand(&mut app);
    events.set_control_flow(ControlFlow::Wait);
    drop(app.view.take());
    if let Some(worker) = app.worker.take() {
        app.cancel.store(true, Ordering::Relaxed);
        let _ = worker.join();
    }
    result.map_err(failed)?;
    app.outcome.unwrap_or(Err(BootstrapError::Cancelled))
}

fn failed(e: impl std::fmt::Display) -> BootstrapError {
    BootstrapError::Failed(e.to_string())
}

struct View {
    surface: Surface<Rc<Window>, Rc<Window>>,
    window: Rc<Window>,
    assets: Assets,
}

impl View {
    fn open(events: &ActiveEventLoop) -> Result<Self> {
        let assets = Assets::new();
        let attrs = Window::default_attributes()
            .with_title("Vellum")
            .with_inner_size(LogicalSize::new(WIDTH, HEIGHT))
            .with_resizable(false)
            .with_window_icon(Some(assets.icon()));
        let window = Rc::new(events.create_window(attrs).map_err(failed)?);
        let context = Context::new(window.clone()).map_err(failed)?;
        let surface = Surface::new(&context, window.clone()).map_err(failed)?;
        Ok(Self {
            surface,
            window,
            assets,
        })
    }

    fn paint(
        &mut self,
        screen: &Screen,
        hover: Option<(Action, u32)>,
        notice: &str,
        bar: f32,
        phase: f32,
    ) -> Result<()> {
        let size = self.window.inner_size();
        let (Some(w), Some(h)) = (NonZeroU32::new(size.width), NonZeroU32::new(size.height)) else {
            return Ok(());
        };
        self.surface.resize(w, h).map_err(failed)?;
        let mut buffer = self.surface.buffer_mut().map_err(failed)?;
        Canvas::new(&mut buffer, size.width, size.height, &self.assets)
            .paint(screen, hover, notice, bar, phase);
        self.window.pre_present_notify();
        buffer.present().map_err(failed)
    }
}

struct App<R> {
    screen: Screen,
    work: Option<Box<Work<R>>>,
    worker: Option<JoinHandle<Result<R>>>,
    picker: Option<browse::Picker>,
    outcome: Option<Result<R>>,
    progress: Arc<Mutex<Progress>>,
    cancel: Arc<AtomicBool>,
    view: Option<View>,
    // X11 keeps the copied command only while its owner is alive.
    clipboard: Option<Clipboard>,
    modifiers: ModifiersState,
    pointer: Option<(u32, u32)>,
    hover: Option<Action>,
    notice: &'static str,
    bar: f32,
    start: Instant,
    next: Instant,
}

impl<R: Send + 'static> App<R> {
    fn start(&mut self, dir: Option<PathBuf>) {
        let Some(work) = self.work.take() else { return };
        let cancel = self.cancel.clone();
        let progress = self.progress.clone();
        self.worker = Some(std::thread::spawn(move || {
            work(dir, &cancel, &mut |stage| *progress.lock().unwrap() = stage)
        }));
    }

    fn tick(&mut self, events: &ActiveEventLoop) {
        if let Some(picker) = &mut self.picker
            && let Screen::Welcome(loc) = &mut self.screen
        {
            match picker.finished(loc) {
                Ok(false) => return,
                Ok(true) => self.notice = "",
                Err(_) => self.notice = "Browse failed",
            }
            self.picker = None;
        }
        if self.worker.as_ref().is_some_and(JoinHandle::is_finished) {
            let result = self
                .worker
                .take()
                .unwrap()
                .join()
                .unwrap_or_else(|_| Err(failed("The download stopped unexpectedly.")));
            self.screen.finish(&result);
            self.outcome = Some(result);
            if !matches!(self.screen, Screen::Error(_)) {
                events.exit();
            }
        } else if let Screen::Download(stage) = &mut self.screen {
            *stage = self.progress.lock().unwrap().clone();
            let target = Status::from(stage).fraction.unwrap_or_default();
            if target < self.bar || target - self.bar < 0.001 {
                self.bar = target;
            } else {
                self.bar += (target - self.bar) * 0.24;
            }
        }
    }

    fn clipboard(&mut self) -> std::result::Result<&mut Clipboard, arboard::Error> {
        if self.clipboard.is_none() {
            self.clipboard = Some(Clipboard::new()?);
        }
        Ok(self.clipboard.as_mut().unwrap())
    }

    fn act(&mut self, events: &ActiveEventLoop, action: Action) {
        self.notice = "";
        match action {
            Action::Close => {
                self.cancel.store(true, Ordering::Relaxed);
                events.exit();
            }
            Action::Browse => {
                if let Screen::Welcome(loc) = &self.screen {
                    match browse::Picker::open(loc) {
                        Ok(picker) => self.picker = Some(picker),
                        Err(_) => self.notice = "Browse failed",
                    }
                }
            }
            Action::Copy => {
                if let Some(text) = self.screen.copy_text() {
                    self.notice = if self.clipboard().and_then(|c| c.set_text(text)).is_ok() {
                        "Copied"
                    } else {
                        "Copy failed"
                    };
                }
            }
            Action::Package(index) => {
                if let Screen::Warning { package, .. } = &mut self.screen {
                    *package = index;
                }
            }
            Action::Install | Action::Retry | Action::Proceed => {
                if let Some(dir) = self.screen.check(action, preflight::available) {
                    self.start(Some(dir));
                }
                self.hover = None;
            }
        }
    }

    fn key(&mut self, events: &ActiveEventLoop, key: &Key, text: Option<&str>) {
        self.notice = "";
        match key {
            Key::Named(NamedKey::Escape) => self.act(events, Action::Close),
            Key::Named(NamedKey::Enter) => match self.screen {
                Screen::Welcome(_) => self.act(events, Action::Install),
                Screen::Warning { .. } => self.act(events, Action::Retry),
                Screen::Error(_) => self.act(events, Action::Close),
                _ => {}
            },
            _ if self.modifiers.control_key() => match key.to_text() {
                Some("o" | "O") => self.act(events, Action::Browse),
                Some("c" | "C") => self.act(events, Action::Copy),
                Some("a" | "A") => {
                    if let Screen::Welcome(loc) = &mut self.screen {
                        loc.selected = true;
                    }
                }
                Some("v" | "V") => {
                    let paste = self.clipboard().and_then(Clipboard::get_text);
                    if let Screen::Welcome(loc) = &mut self.screen {
                        match paste {
                            Ok(value) => {
                                loc.edit(value.trim_end_matches(['\r', '\n']), false, false);
                            }
                            Err(_) => self.notice = "Paste failed",
                        }
                    }
                }
                _ => {}
            },
            _ => {
                if let Screen::Welcome(loc) = &mut self.screen {
                    match key {
                        Key::Named(NamedKey::Backspace) => loc.edit("", true, false),
                        Key::Named(NamedKey::Delete) => loc.edit("", false, true),
                        Key::Named(NamedKey::ArrowLeft) => loc.left(),
                        Key::Named(NamedKey::ArrowRight) => loc.right(),
                        Key::Named(NamedKey::Home) => {
                            loc.selected = false;
                            loc.cursor = 0;
                        }
                        Key::Named(NamedKey::End) => {
                            loc.selected = false;
                            loc.cursor = loc.text.len();
                        }
                        _ => {
                            if let Some(text) = text.filter(|s| !s.chars().any(char::is_control)) {
                                loc.edit(text, false, false);
                            }
                        }
                    }
                }
            }
        }
    }

    fn fail(&mut self, events: &ActiveEventLoop, err: BootstrapError) {
        self.outcome = Some(Err(err));
        events.exit();
    }
}

impl<T: 'static, R: Send + 'static> ApplicationHandler<T> for App<R> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_none() {
            match View::open(events) {
                Ok(view) => self.view = Some(view),
                Err(err) => return self.fail(events, err),
            }
            if matches!(self.screen, Screen::Download(_)) {
                self.start(None);
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        let Some(view) = self.view.as_mut().filter(|v| v.window.id() == id) else {
            return;
        };
        let window = view.window.clone();
        match event {
            WindowEvent::CloseRequested => self.act(events, Action::Close),
            WindowEvent::MouseInput { .. } | WindowEvent::KeyboardInput { .. }
                if self.picker.is_some() =>
            {
                return;
            }
            WindowEvent::CursorMoved { position, .. } => {
                let size = window.inner_size();
                let scale = (f64::from(size.width) / f64::from(WIDTH))
                    .min(f64::from(size.height) / f64::from(HEIGHT));
                let point = ((position.x / scale) as u32, (position.y / scale) as u32);
                let previous = self.pointer.replace(point);
                let hover = self.screen.hit(point);
                // The reflection follows the pointer along the button's rim.
                if self.hover == hover
                    && (hover.is_none() || previous.map(|p| p.0) == Some(point.0))
                {
                    return;
                }
                self.hover = hover;
            }
            WindowEvent::CursorLeft { .. } => {
                self.pointer = None;
                self.hover = None;
            }
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state: ElementState::Pressed,
                ..
            } => {
                if let Some(action) = self.hover {
                    self.act(events, action);
                } else if let Some(point) = self.pointer
                    && screen::FIELD.contains(point)
                    && let Screen::Welcome(loc) = &mut self.screen
                {
                    view.assets.place_cursor(loc, point.0);
                }
            }
            WindowEvent::ModifiersChanged(mods) => self.modifiers = mods.state(),
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                self.key(events, &event.logical_key, event.text.as_deref());
            }
            WindowEvent::RedrawRequested => {
                let phase = 0.5 - 0.5 * (self.start.elapsed().as_secs_f32() * 3.0).cos();
                let hover = self.hover.zip(self.pointer.map(|p| p.0));
                if let Err(err) = view.paint(&self.screen, hover, self.notice, self.bar, phase) {
                    self.fail(events, err);
                }
                return;
            }
            WindowEvent::Resized(_) => {}
            _ => return,
        }
        window.request_redraw();
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        if (self.worker.is_some() || self.picker.is_some()) && !events.exiting() {
            if Instant::now() >= self.next {
                self.tick(events);
                if let Some(view) = &self.view {
                    view.window.request_redraw();
                }
                self.next = Instant::now() + Duration::from_millis(16);
            }
            events.set_control_flow(ControlFlow::WaitUntil(self.next));
        } else {
            events.set_control_flow(ControlFlow::Wait);
        }
    }
}
