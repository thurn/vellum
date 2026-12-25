//! The installer's Win32 window: centered, without a title bar, movable from anywhere, and drawn
//! once per refresh of the display while a thread does the work.
#![expect(
    unsafe_code,
    reason = "Desktop Window Manager calls winit does not make"
)]

use std::num::NonZeroU32;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use softbuffer::{Context, Surface};
use vellum_update::BootstrapError;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DwmFlush, DwmSetWindowAttribute};
use winit::application::ApplicationHandler;
use winit::dpi::{PhysicalPosition, PhysicalSize};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::{ActiveEventLoop, ControlFlow, EventLoop};
use winit::keyboard::{Key, NamedKey};
use winit::platform::run_on_demand::EventLoopExtRunOnDemand;
use winit::platform::windows::{CornerPreference, IconExtWindows, WindowAttributesExtWindows};
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::{CursorIcon, Icon, Window, WindowId};

use crate::Step;
use crate::art::Art;
use crate::canvas::Canvas;
use crate::scene::{Button, HEIGHT, Scene, WIDTH};

/// The shortest time between two frames. `DwmFlush` waits for the display, so this only bounds a
/// system where that call returns at once.
const FRAME: Duration = Duration::from_millis(6);
/// The longest step one frame may advance the animation by, after the window was dragged or the
/// computer slept.
const LONGEST_STEP: f32 = 0.05;
/// How long a closed window's worker may take to notice before the process stops waiting for it.
const STOP: Duration = Duration::from_secs(2);

type Outcome<R> = Result<R, BootstrapError>;
type Work<R> = dyn Fn(&AtomicBool, &mut dyn FnMut(Step)) -> Outcome<R> + Send + Sync;

/// Runs `work` on a thread behind the installer window, and again whenever the player presses
/// Retry after a failure. Returns once it succeeds or the player closes the window, which gives
/// [`BootstrapError::Cancelled`].
pub fn run<T: 'static, R: Send + 'static>(
    events: &mut EventLoop<T>,
    work: impl Fn(&AtomicBool, &mut dyn FnMut(Step)) -> Outcome<R> + Send + Sync + 'static,
) -> Outcome<R> {
    let still = vellum_preferences::reduce_motion() == Some(true);
    let mut app = App {
        scene: Scene::new(still),
        work: Arc::new(work),
        worker: None,
        step: Arc::new(Mutex::new(Step::Connecting)),
        cancel: Arc::default(),
        outcome: Err(BootstrapError::Cancelled),
        done: false,
        view: None,
        pointer: (0.0, 0.0),
        last: Instant::now(),
    };
    let ran = events.run_app_on_demand(&mut app);
    events.set_control_flow(ControlFlow::Wait);
    drop(app.view.take());
    app.cancel.store(true, Ordering::Relaxed);
    if let Some(worker) = app.worker.take() {
        let closed = Instant::now();
        while !worker.is_finished() && closed.elapsed() < STOP {
            std::thread::sleep(Duration::from_millis(5));
        }
    }
    ran.map_err(failed)?;
    app.outcome
}

fn failed(error: impl std::fmt::Display) -> BootstrapError {
    BootstrapError::Failed(error.to_string())
}

struct View {
    surface: Surface<Rc<Window>, Rc<Window>>,
    window: Rc<Window>,
    art: Art,
    size: PhysicalSize<u32>,
}

impl View {
    /// Opens the window at the center of the main display with its first frame already drawn.
    fn open(events: &ActiveEventLoop, scene: &Scene) -> Outcome<Self> {
        let icon = Icon::from_resource(1, None).ok();
        let monitor = events
            .primary_monitor()
            .or_else(|| events.available_monitors().next());
        let scale = monitor
            .as_ref()
            .map_or(1.0, winit::monitor::MonitorHandle::scale_factor);
        let size = physical_size(scale);
        let mut attributes = Window::default_attributes()
            .with_title("Vellum")
            .with_inner_size(size)
            .with_resizable(false)
            .with_decorations(false)
            .with_visible(false)
            .with_window_icon(icon.clone())
            .with_taskbar_icon(icon)
            // Windows 11 gives a rounded window its shadow. winit's own shadow, which Windows 10
            // would need, leaves a pale line along the top edge.
            .with_corner_preference(CornerPreference::Round);
        if let Some(monitor) = &monitor {
            attributes =
                attributes.with_position(centered(monitor.position(), monitor.size(), size));
        }
        let window = Rc::new(events.create_window(attributes).map_err(failed)?);
        let context = Context::new(window.clone()).map_err(failed)?;
        let surface = Surface::new(&context, window.clone()).map_err(failed)?;
        let size = window.inner_size();
        let mut view = Self {
            surface,
            art: Art::new(size.width as usize, size.height as usize, scale_of(size)),
            window,
            size,
        };
        // Windows discards what is drawn into a hidden window, and shows a blank one until the
        // first frame. A cloaked window is drawn into and not shown.
        view.cloak(true);
        view.window.set_visible(true);
        let painted = view.paint(scene);
        view.cloak(false);
        view.window.focus_window();
        painted.map(|()| view)
    }

    fn cloak(&self, cloaked: bool) {
        let Ok(handle) = self.window.window_handle() else {
            return;
        };
        let RawWindowHandle::Win32(handle) = handle.as_raw() else {
            return;
        };
        let value = i32::from(cloaked);
        // SAFETY: `handle` is this live window's, and the attribute is a four-byte BOOL.
        unsafe {
            DwmSetWindowAttribute(
                handle.hwnd.get() as *mut _,
                DWMWA_CLOAK as u32,
                (&raw const value).cast(),
                size_of::<i32>() as u32,
            );
        }
    }

    fn paint(&mut self, scene: &Scene) -> Outcome<()> {
        let size = self.window.inner_size();
        let (Some(width), Some(height)) =
            (NonZeroU32::new(size.width), NonZeroU32::new(size.height))
        else {
            return Ok(());
        };
        let (columns, rows) = (size.width as usize, size.height as usize);
        if size != self.size {
            self.art = Art::new(columns, rows, scale_of(size));
            self.size = size;
        }
        self.surface.resize(width, height).map_err(failed)?;
        let mut buffer = self.surface.buffer_mut().map_err(failed)?;
        scene.paint(
            &mut Canvas {
                pixels: &mut buffer,
                width: columns,
                height: rows,
                scale: scale_of(size),
            },
            &self.art,
        );
        buffer.present().map_err(failed)
    }
}

fn physical_size(scale: f64) -> PhysicalSize<u32> {
    PhysicalSize::new(
        (f64::from(WIDTH) * scale).round() as u32,
        (f64::from(HEIGHT) * scale).round() as u32,
    )
}

fn scale_of(size: PhysicalSize<u32>) -> f32 {
    (size.width as f32 / WIDTH).min(size.height as f32 / HEIGHT)
}

fn centered(
    origin: PhysicalPosition<i32>,
    screen: PhysicalSize<u32>,
    window: PhysicalSize<u32>,
) -> PhysicalPosition<i32> {
    let middle = |start: i32, whole: u32, part: u32| start + (whole as i32 - part as i32) / 2;
    PhysicalPosition::new(
        middle(origin.x, screen.width, window.width),
        middle(origin.y, screen.height, window.height),
    )
}

struct App<R> {
    scene: Scene,
    work: Arc<Work<R>>,
    worker: Option<JoinHandle<Outcome<R>>>,
    /// The worker's latest step. Only the newest matters, so a fast download queues nothing.
    step: Arc<Mutex<Step>>,
    cancel: Arc<AtomicBool>,
    outcome: Outcome<R>,
    /// Whether the work succeeded, after which the window stays only until its bar is full.
    done: bool,
    view: Option<View>,
    pointer: (f32, f32),
    last: Instant,
}

impl<R: Send + 'static> App<R> {
    fn start(&mut self) {
        let (work, cancel, step) = (self.work.clone(), self.cancel.clone(), self.step.clone());
        *step.lock().unwrap_or_else(PoisonError::into_inner) = Step::Connecting;
        self.worker = Some(std::thread::spawn(move || {
            work(&cancel, &mut |next| {
                *step.lock().unwrap_or_else(PoisonError::into_inner) = next;
            })
        }));
    }

    fn advance(&mut self, events: &ActiveEventLoop) {
        let now = Instant::now();
        let seconds = (now - self.last).as_secs_f32().min(LONGEST_STEP);
        self.last = now;
        if self.worker.as_ref().is_some_and(JoinHandle::is_finished) {
            let result = self
                .worker
                .take()
                .expect("a finished worker")
                .join()
                .unwrap_or_else(|_| Err(failed("The installer stopped unexpectedly.")));
            match result {
                Err(BootstrapError::Failed(why)) => self.scene.error = Some(why),
                Err(BootstrapError::Cancelled) => events.exit(),
                Ok(value) => {
                    self.outcome = Ok(value);
                    self.done = true;
                }
            }
        }
        self.scene.step = if self.done {
            Step::Starting
        } else {
            *self.step.lock().unwrap_or_else(PoisonError::into_inner)
        };
        self.scene.tick(seconds);
        if self.done && self.scene.full() {
            events.exit();
        }
    }

    fn press(&mut self, events: &ActiveEventLoop, button: Button) {
        match button {
            Button::Close => {
                self.cancel.store(true, Ordering::Relaxed);
                events.exit();
            }
            Button::Retry => {
                self.scene.retry();
                self.start();
            }
        }
    }

    fn point(&mut self, pointer: Option<(f32, f32)>) {
        self.pointer = pointer.unwrap_or((-1.0, -1.0));
        self.scene.hover = self.scene.hit(self.pointer);
        if let Some(view) = &self.view {
            view.window.set_cursor(if self.scene.hover.is_some() {
                CursorIcon::Pointer
            } else {
                CursorIcon::Default
            });
        }
    }
}

impl<T: 'static, R: Send + 'static> ApplicationHandler<T> for App<R> {
    fn resumed(&mut self, events: &ActiveEventLoop) {
        if self.view.is_some() {
            return;
        }
        // The download starts before the window's pictures are drawn, not after.
        self.start();
        match View::open(events, &self.scene) {
            Ok(view) => {
                self.view = Some(view);
                self.last = Instant::now();
            }
            Err(error) => {
                self.outcome = Err(error);
                events.exit();
            }
        }
    }

    fn window_event(&mut self, events: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => self.press(events, Button::Close),
            WindowEvent::CursorMoved { position, .. } => {
                let scale = self.view.as_ref().map_or(1.0, |view| scale_of(view.size));
                self.point(Some((position.x as f32 / scale, position.y as f32 / scale)));
            }
            WindowEvent::CursorLeft { .. } => self.point(None),
            WindowEvent::MouseInput {
                button: MouseButton::Left,
                state: ElementState::Pressed,
                ..
            } => match self.scene.hit(self.pointer) {
                Some(button) => self.press(events, button),
                None => {
                    if let Some(view) = &self.view {
                        let _ = view.window.drag_window();
                    }
                }
            },
            WindowEvent::KeyboardInput { event, .. } if event.state.is_pressed() => {
                match event.logical_key {
                    Key::Named(NamedKey::Escape) => self.press(events, Button::Close),
                    Key::Named(NamedKey::Enter) if self.scene.error.is_some() => {
                        self.press(events, Button::Retry);
                    }
                    _ => {}
                }
            }
            WindowEvent::RedrawRequested => {
                self.advance(events);
                let Some(view) = &mut self.view else { return };
                if let Err(error) = view.paint(&self.scene) {
                    self.outcome = Err(error);
                    events.exit();
                    return;
                }
                // Waits until the display has taken this frame, so the next one starts in step
                // with it at any refresh rate.
                // SAFETY: the call takes no arguments.
                unsafe {
                    DwmFlush();
                }
            }
            _ => {}
        }
    }

    fn about_to_wait(&mut self, events: &ActiveEventLoop) {
        let next = self.last + FRAME;
        if Instant::now() >= next
            && let Some(view) = &self.view
        {
            view.window.request_redraw();
        }
        events.set_control_flow(ControlFlow::WaitUntil(next));
    }
}
