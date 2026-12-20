//! The macOS calls the host makes that winit does not: the layer-backed view whose
//! `CAMetalLayer` the library draws into, a display link on it that paces frames, and where the
//! pointer is now. Ported from the developer host's `vellum_host/src/macos.rs`.
//!
//! The library is given the layer and never the view. Given a view, wgpu's Metal backend makes
//! its own layer of an Objective-C class registered under a fixed name, and a second copy of the
//! library in the process (after a swap) would panic registering the same name again.
#![expect(unsafe_code, reason = "AppKit and Core Animation calls through objc2")]

use std::ffi::c_void;
use std::ptr::NonNull;
use std::time::Duration;

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel};
use objc2_app_kit::{NSApplication, NSAutoresizingMaskOptions, NSEvent, NSEventType, NSView};
#[cfg(feature = "test-hooks")]
use objc2_foundation::NSSize;
use objc2_foundation::{NSEdgeInsets, NSObject, NSPoint, NSRect, NSRunLoop, NSRunLoopCommonModes};
use objc2_quartz_core::{CACurrentMediaTime, CADisplayLink, CAFrameRateRange, CAMetalLayer};
use winit::dpi::PhysicalPosition;
use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
use winit::window::Window;

#[path = "macos_text.rs"]
mod text;

define_class!(
    // SAFETY: a subclass of `NSView` that overrides only `hitTest:`, and has no `Drop`.
    #[unsafe(super(NSView, objc2_app_kit::NSResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "VellumDesktopMetalView"]
    struct MetalView;

    impl MetalView {
        /// Lets every mouse event through to winit's view beneath, which reads them.
        // SAFETY: `hitTest:` takes a point and returns a view or nil.
        #[unsafe(method(hitTest:))]
        fn hit_test(&self, _point: NSPoint) -> *mut NSView {
            std::ptr::null_mut()
        }
    }
);

/// The view over the window's content that holds the layer the library draws into.
pub struct Surface {
    pub text: text::Overlay,
    view: Retained<MetalView>,
    layer: Retained<CAMetalLayer>,
}

impl Surface {
    /// A layer-backed view filling `window`'s content view, with a `CAMetalLayer` the host made.
    /// `None` where the window has no `AppKit` view or this is not the main thread.
    pub fn new(window: &Window) -> Option<Surface> {
        let mtm = MainThreadMarker::new()?;
        let content = content_view(window)?;
        let frame = content.bounds();
        // SAFETY: `initWithFrame:` on a freshly allocated view.
        let view: Retained<MetalView> =
            unsafe { msg_send![MetalView::alloc(mtm), initWithFrame: frame] };
        let layer = CAMetalLayer::new();
        // A layer-hosting view: the layer is set before `wantsLayer`, so AppKit leaves it alone.
        view.setLayer(Some(&layer));
        view.setWantsLayer(true);
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable
                | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        content.addSubview(&view);
        let surface = Surface {
            view,
            layer,
            text: text::Overlay::new(content),
        };
        surface.fit(window.scale_factor());
        Some(surface)
    }

    /// Keeps the layer's frame and scale in step with the view, after a resize or a move to a
    /// display of another scale.
    pub fn fit(&self, scale: f64) {
        self.layer.setFrame(self.view.bounds());
        self.layer.setContentsScale(scale);
        self.text.fit();
    }

    /// The edges of the view that the system keeps something over, in points: on a Mac laptop
    /// with a camera notch, the band at the top that the notch covers while the window fills the
    /// screen.
    ///
    /// The host enters full screen as winit's simple full screen, which sets the window's frame
    /// to the whole screen without making it a native full-screen window. `AppKit` reports a
    /// zero `safeAreaInsets` on the view of such a window, though the notch covers its top, so
    /// the view's own insets alone left the title of a prompt under the notch. The screen's
    /// `safeAreaInsets` (macOS 12) says where the notch is whatever the window's mode, so this
    /// takes the part of the screen's unsafe edges that the view overlaps, and keeps the view's
    /// own insets where they are larger. A window that does not reach the screen's top edge gets
    /// zero, since the menu bar keeps windows below the notch.
    pub fn safe_area(&self) -> crate::ffi::VellumInsets {
        let own = self.view.safeAreaInsets();
        let screen = self.screen_insets();
        crate::ffi::VellumInsets {
            top: own.top.max(screen.top) as f32,
            right: own.right.max(screen.right) as f32,
            bottom: own.bottom.max(screen.bottom) as f32,
            left: own.left.max(screen.left) as f32,
        }
    }

    /// How far each of the screen's unsafe edges reaches into the view, in points, or zero where
    /// the view has no window or the window no screen.
    fn screen_insets(&self) -> NSEdgeInsets {
        let none = NSEdgeInsets {
            top: 0.0,
            left: 0.0,
            bottom: 0.0,
            right: 0.0,
        };
        let Some(window) = self.view.window() else {
            return none;
        };
        let Some(screen) = window.screen() else {
            return none;
        };
        let inset = screen.safeAreaInsets();
        let view =
            window.convertRectToScreen(self.view.convertRect_toView(self.view.bounds(), None));
        let edges = crate::safe_area::overlap(
            rect(screen.frame()),
            crate::safe_area::Edges {
                top: inset.top,
                left: inset.left,
                bottom: inset.bottom,
                right: inset.right,
            },
            rect(view),
        );
        NSEdgeInsets {
            top: edges.top,
            left: edges.left,
            bottom: edges.bottom,
            right: edges.right,
        }
    }

    /// The layer, as `vellum_client_surface_window` takes it.
    pub fn layer(&self) -> *mut c_void {
        Retained::as_ptr(&self.layer).cast_mut().cast()
    }
}

/// `rect` in the host's own type, in the same screen coordinates.
fn rect(rect: NSRect) -> crate::safe_area::Rect {
    crate::safe_area::Rect {
        x: rect.origin.x,
        y: rect.origin.y,
        width: rect.size.width,
        height: rect.size.height,
    }
}

/// winit's content view of `window`.
fn content_view(window: &Window) -> Option<&NSView> {
    let RawWindowHandle::AppKit(handle) = window.window_handle().ok()?.as_raw() else {
        return None;
    };
    let view: NonNull<NSView> = handle.ns_view.cast();
    // SAFETY: winit's AppKit handle points at the window's live content view, which outlives
    // the window's borrow, and it is used only on the main thread.
    Some(unsafe { view.as_ref() })
}

/// What the display link's target holds: what to do on each tick.
struct Ivars {
    tick: Box<dyn Fn()>,
}

define_class!(
    // SAFETY: a subclass of `NSObject`, which has no subclassing requirements, with no `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "VellumDesktopDisplayLinkTicker"]
    #[ivars = Ivars]
    struct Ticker;

    impl Ticker {
        // SAFETY: `tick:` takes the `CADisplayLink` that fired, as the link calls it.
        #[unsafe(method(tick:))]
        fn tick(&self, _link: &CADisplayLink) {
            (self.ivars().tick)();
        }
    }
);

/// A display link on the surface's view: a timer macOS fires once per display refresh, at the
/// rate the library asks for. Without one, winit's on-demand redraws never ask for more than
/// macOS chooses, and a window ran at 60 Hz on a 120 Hz display.
pub struct DisplayLink {
    link: Retained<CADisplayLink>,
    running: bool,
    hz: f32,
}

impl DisplayLink {
    /// A paused display link on `surface`'s view at `hz` frames a second, calling `tick` on
    /// each refresh. `None` off the main thread.
    pub fn new(surface: &Surface, hz: f32, tick: impl Fn() + 'static) -> Option<Self> {
        let mtm = MainThreadMarker::new()?;
        let ticker = Ticker::alloc(mtm).set_ivars(Ivars {
            tick: Box::new(tick),
        });
        // SAFETY: `NSObject`'s `init` on a freshly allocated object.
        let ticker: Retained<Ticker> = unsafe { msg_send![super(ticker), init] };
        let target: &AnyObject = &ticker;
        // SAFETY: NSView's `displayLinkWithTarget:selector:` (macOS 14); `tick:` is a method of
        // `Ticker` that takes the display link, and the link retains its target.
        let link = unsafe {
            surface
                .view
                .displayLinkWithTarget_selector(target, sel!(tick:))
        };
        link.setPreferredFrameRateRange(range(hz));
        // SAFETY: CADisplayLink's `addToRunLoop:forMode:` with the main run loop in the common
        // modes, so ticks continue while the window is resized or a menu is open.
        unsafe { link.addToRunLoop_forMode(&NSRunLoop::mainRunLoop(), NSRunLoopCommonModes) };
        link.setPaused(true);
        Some(Self {
            link,
            running: false,
            hz,
        })
    }

    /// Asks for `hz` frames a second from now on.
    pub fn set_rate(&mut self, hz: f32) {
        if hz > 0.0 && (hz - self.hz).abs() > 0.01 {
            self.hz = hz;
            self.link.setPreferredFrameRateRange(range(hz));
        }
    }

    /// Runs the link while frames are wanted and pauses it otherwise.
    pub fn set_running(&mut self, running: bool) {
        if self.running != running {
            self.running = running;
            self.link.setPaused(!running);
        }
    }
}

/// The frame rate range that asks for exactly `hz`.
fn range(hz: f32) -> CAFrameRateRange {
    CAFrameRateRange {
        minimum: hz,
        maximum: hz,
        preferred: hz,
    }
}

impl Drop for DisplayLink {
    fn drop(&mut self) {
        self.link.invalidate();
    }
}

/// Where the pointer is now over `window`'s content view, in physical pixels from its top
/// left, as the window server has it rather than as the mouse events waiting for the app say.
/// The move events of a drag can reach the app a tenth of a second late, in bursts, while the
/// cursor on screen does not wait for them. `None` where the window has no `AppKit` view or this
/// is not the main thread.
///
/// The position is `NSEvent`'s `mouseLocation`, the cursor's own. `NSWindow`'s
/// `mouseLocationOutsideOfEventStream` waits for the same events: a player's capture under load
/// showed the dragged card held in place for up to 1000 ms, then jumping 413 points, while every
/// frame was drawn on time.
///
/// It also says whether the window server still has a mouse button down, read after the
/// position. A release the app has not taken yet is already up there, and the position read
/// after it is where the cursor went next. A player who clicked a menu button and moved on at
/// once had that later position reach the client before the release, so the press seemed to
/// leave the button, and the click did nothing.
pub fn pointer_now(window: &Window) -> Option<(PhysicalPosition<f64>, bool)> {
    MainThreadMarker::new()?;
    let view = content_view(window)?;
    let in_window = view
        .window()?
        .convertPointFromScreen(NSEvent::mouseLocation());
    // winit's view is flipped, so this is from its top left, as winit's own mouse events are.
    let in_view = view.convertPoint_fromView(in_window, None);
    let scale = window.scale_factor();
    let down = NSEvent::pressedMouseButtons() != 0;
    Some((
        PhysicalPosition::new(in_view.x * scale, in_view.y * scale),
        down,
    ))
}

/// How long ago macOS stamped the mouse, scroll, gesture or key event `AppKit` is dispatching, or
/// `None` outside such an event or off the main thread. winit turns the event into a window event
/// while `AppKit` dispatches it, so the host calls this from the window event, and the frame log
/// keeps the stamp beside the time the client took the event.
///
/// Another app's event tap sits between the stamp and the app: a filtering tap on mouse drags,
/// scrolls or keys (as `BetterTouchTool` installs) holds each event until that app's thread
/// returns it, and macOS gives up on a tap only after about a second. A player's capture under load showed a
/// dragged card standing still for up to 1000 ms while every frame was drawn on time.
pub fn event_age() -> Option<Duration> {
    let mtm = MainThreadMarker::new()?;
    let event = NSApplication::sharedApplication(mtm).currentEvent()?;
    let stamped = [
        NSEventType::MouseMoved,
        NSEventType::LeftMouseDown,
        NSEventType::LeftMouseUp,
        NSEventType::LeftMouseDragged,
        NSEventType::RightMouseDown,
        NSEventType::RightMouseUp,
        NSEventType::RightMouseDragged,
        NSEventType::OtherMouseDown,
        NSEventType::OtherMouseUp,
        NSEventType::OtherMouseDragged,
        NSEventType::KeyDown,
        NSEventType::KeyUp,
        // Scrolls and trackpad gestures pass through event taps as clicks and keys do, so their
        // age is the scroll's lag on screen.
        NSEventType::ScrollWheel,
        NSEventType::Magnify,
        NSEventType::Rotate,
    ];
    if !stamped.contains(&event.r#type()) {
        return None;
    }
    // An event's time stamp and `CACurrentMediaTime` are both seconds since the machine
    // started, not counting sleep.
    let age = CACurrentMediaTime() - event.timestamp();
    Some(Duration::try_from_secs_f64(age).unwrap_or(Duration::ZERO))
}

/// A standalone `CAMetalLayer` with no window, used by `--layer` under `test-hooks` so a
/// headless swap exercises a real Metal surface rather than an offscreen texture.
#[cfg(feature = "test-hooks")]
pub struct HeadlessLayer {
    layer: Retained<CAMetalLayer>,
}

#[cfg(feature = "test-hooks")]
impl HeadlessLayer {
    /// Creates a `CAMetalLayer` sized to `width` by `height` pixels at scale 1.
    pub fn new(width: u32, height: u32) -> Self {
        let size = NSSize::new(f64::from(width), f64::from(height));
        let layer = CAMetalLayer::new();
        layer.setFrame(NSRect::new(NSPoint::new(0.0, 0.0), size));
        layer.setContentsScale(1.0);
        layer.setDrawableSize(size);
        Self { layer }
    }

    /// Gives `client` this layer via `vellum_client_surface_window`.
    pub fn attach(
        &self,
        client: &mut crate::client::Client,
        size: (u32, u32),
    ) -> Result<(), String> {
        let ptr = Retained::as_ptr(&self.layer).cast_mut().cast();
        // SAFETY: `self.layer` is a live `CAMetalLayer` that outlives `client` in `offscreen::run`.
        unsafe {
            client.surface_window(
                crate::ffi::VELLUM_WINDOW_APPKIT_VIEW,
                (ptr, std::ptr::null_mut()),
                size,
                1.0,
                crate::ffi::VellumInsets::default(),
            )
        }
    }
}
