//! When each drawable a surface presented reached the display.
//!
//! The time a host submits a frame says nothing about when the player saw it: the window server
//! can hold a drawable for a refresh or more, or skip it for a newer one. A frame counter fed by
//! submissions read 120 while a dragged card moved in uneven steps. Metal reports the real time
//! through the drawable (`MTLDrawable`'s `presentedTime` and `addPresentedHandler:`), but wgpu
//! keeps the drawable to itself. So on Apple platforms the surface changes its `CAMetalLayer`'s
//! class to a subclass whose `nextDrawable` adds a presented handler to every drawable the layer
//! hands wgpu. Other platforms, and the iOS simulator, whose drawables have no presented
//! handlers, report no presentations, and their hosts count submissions.

use std::time::Instant;

/// One drawable the surface presented, and what the display did with it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Presentation {
    /// The drawable's number, as `Presented::Shown`'s `drawable` gave it.
    pub drawable: u64,
    /// When it appeared on the display, or `None` when the display skipped it for a newer one.
    pub at: Option<Instant>,
}

#[cfg(target_vendor = "apple")]
pub(crate) use apple::{acquired, take, watch};

#[cfg(not(target_vendor = "apple"))]
pub(crate) fn watch(_surface: &wgpu::Surface<'_>) -> Option<usize> {
    None
}

#[cfg(not(target_vendor = "apple"))]
pub(crate) fn acquired(_layer: usize) -> Option<u64> {
    None
}

#[cfg(not(target_vendor = "apple"))]
pub(crate) fn take(_layer: usize, _into: &mut Vec<Presentation>) {}

#[cfg(target_vendor = "apple")]
#[allow(unsafe_code)]
mod apple {
    use std::cell::Cell;
    use std::ffi::CString;
    use std::ptr::NonNull;
    use std::sync::{Mutex, OnceLock, PoisonError};
    use std::time::{Duration, Instant};

    use block2::RcBlock;
    use objc2::rc::Retained;
    use objc2::runtime::{
        AnyClass, AnyObject, ClassBuilder, NSObjectProtocol, ProtocolObject, Sel,
    };
    use objc2::{ClassType, msg_send, sel};
    use objc2_metal::MTLDrawable;
    use objc2_quartz_core::{CACurrentMediaTime, CAMetalDrawable, CAMetalLayer};

    use super::Presentation;

    /// The most presentations kept for a host that has not taken them. A host that never asks
    /// (one that counts submissions) then holds a few kilobytes, not a growing list.
    const KEPT: usize = 256;

    /// Presentations from Metal's handlers, which run on a thread of Metal's, each with the
    /// address of the layer that handed out the drawable. A process has one window surface, or
    /// two while a new library takes over the window, so a list beats a map.
    static PRESENTED: Mutex<Vec<(usize, Presentation)>> = Mutex::new(Vec::new());

    thread_local! {
        /// The layer and number of the drawable this thread was last handed. wgpu asks for a
        /// drawable on the thread that presents, inside `get_current_texture`, so the surface
        /// reads this right after that call returns.
        static ACQUIRED: Cell<Option<(usize, u64)>> = const { Cell::new(None) };
    }

    /// The prefix of the name of the `CAMetalLayer` subclass that reports presentations. Each
    /// copy of the library adds a number after it, so two copies never share a name.
    const CLASS_PREFIX: &str = "VellumPresentationTimedLayer";

    /// This library's `CAMetalLayer` subclass whose `nextDrawable` adds a presented handler to
    /// each drawable it returns, made the first time a surface is watched.
    ///
    /// The class is made at run time under a name no class in the process has yet, not with
    /// `define_class!` and a fixed name. When a new copy of the library takes over the window
    /// (the in-app update swap), the old copy stays loaded with its class registered. A second
    /// class of the same name cannot be registered, and `define_class!` panics when it tries.
    /// The new copy cannot reuse the old copy's class either: that class's method records
    /// presentations in the old copy's `PRESENTED`, which the new copy never reads.
    static TIMED_LAYER: OnceLock<&'static AnyClass> = OnceLock::new();

    fn timed_layer() -> &'static AnyClass {
        TIMED_LAYER.get_or_init(|| {
            let superclass = CAMetalLayer::class();
            let mut builder = (1..)
                .find_map(|copy: u32| {
                    let name = if copy == 1 {
                        CLASS_PREFIX.to_owned()
                    } else {
                        format!("{CLASS_PREFIX}{copy}")
                    };
                    let name = CString::new(name).expect("a class name has no NUL");
                    ClassBuilder::new(&name, superclass)
                })
                .expect("some class name is free");
            // SAFETY: `next_drawable` takes the receiver and selector and returns an optional
            // autoreleased drawable, as `CAMetalLayer` declares `nextDrawable`. The class adds
            // no instance variables, so an existing `CAMetalLayer` may take it (`watch`).
            unsafe {
                builder.add_method(
                    sel!(nextDrawable),
                    next_drawable as unsafe extern "C-unwind" fn(_, _) -> _,
                );
            }
            builder.register()
        })
    }

    /// The subclass's `nextDrawable`: returns what `CAMetalLayer`'s own `nextDrawable` returned,
    /// after adding a presented handler to it.
    unsafe extern "C-unwind" fn next_drawable(layer: &AnyObject, _: Sel) -> *mut AnyObject {
        // SAFETY: the receiver is a `CAMetalLayer` (the class is its subclass), and its own
        // `nextDrawable` takes nothing and returns an optional drawable.
        let drawable: Option<Retained<ProtocolObject<dyn CAMetalDrawable>>> =
            unsafe { msg_send![super(layer, CAMetalLayer::class()), nextDrawable] };
        match drawable {
            Some(drawable) => {
                observe(address(layer), &drawable);
                Retained::autorelease_return(drawable).cast()
            }
            None => std::ptr::null_mut(),
        }
    }

    /// Whether `class` is the presentation-reporting subclass of another copy of this library,
    /// loaded earlier in the process.
    fn other_copys(class: &AnyClass) -> bool {
        class.superclass() == Some(CAMetalLayer::class())
            && class
                .name()
                .to_str()
                .is_ok_and(|name| name.starts_with(CLASS_PREFIX))
    }

    fn address<T>(layer: &T) -> usize {
        std::ptr::from_ref(layer).addr()
    }

    /// Makes `surface`'s layer report when each of its drawables reaches the display, and
    /// returns the layer's address, which `acquired` and `take` are asked with. `None` when the
    /// surface is not drawn by Metal, or its layer is a class of the host's own, which this
    /// leaves alone.
    pub(crate) fn watch(surface: &wgpu::Surface<'_>) -> Option<usize> {
        // SAFETY: the hal surface is read for its layer while `surface` is alive. The guard is
        // released before this returns, and the layer is retained by the surface.
        let hal = unsafe { surface.as_hal::<wgpu::hal::api::Metal>() }?;
        let layer = hal.render_layer().lock();
        let object: &AnyObject = &layer;
        let class = object.class();
        let timed = timed_layer();
        if class == timed {
            return Some(address(object));
        }
        // A layer an earlier copy of the library watched takes this copy's class, so that its
        // presentations reach this copy's `PRESENTED`.
        if class != CAMetalLayer::class() && !other_copys(class) {
            return None;
        }
        // SAFETY: the class is a subclass of `CAMetalLayer`, adds no instance variables and
        // overrides one method compatibly (`timed_layer`). The layer's class is `CAMetalLayer`
        // or another copy's subclass of it with the same layout: wgpu made the layer, or the host
        // made it a plain `CAMetalLayer`.
        unsafe { AnyObject::set_class(object, timed) };
        Some(address(object))
    }

    /// The number of the drawable `layer` last handed this thread, once.
    pub(crate) fn acquired(layer: usize) -> Option<u64> {
        ACQUIRED
            .take()
            .filter(|&(from, _)| from == layer)
            .map(|(_, drawable)| drawable)
    }

    /// Moves the presentations of `layer`'s drawables that have come in into `into`, oldest
    /// first.
    pub(crate) fn take(layer: usize, into: &mut Vec<Presentation>) {
        let mut presented = PRESENTED.lock().unwrap_or_else(PoisonError::into_inner);
        presented.retain(|&(from, presentation)| {
            if from == layer {
                into.push(presentation);
            }
            from != layer
        });
    }

    fn observe(layer: usize, drawable: &ProtocolObject<dyn CAMetalDrawable>) {
        // The iOS simulator's drawables lack `addPresentedHandler:`, and sending it panicked
        // the phone smoke. There the surface reports no presentations, as other platforms do.
        static HANDLES: OnceLock<bool> = OnceLock::new();
        if !*HANDLES.get_or_init(|| drawable.respondsToSelector(sel!(addPresentedHandler:))) {
            return;
        }
        let number = drawable.drawableID() as u64;
        ACQUIRED.set(Some((layer, number)));
        let handler = RcBlock::new(move |shown: NonNull<ProtocolObject<dyn MTLDrawable>>| {
            // SAFETY: Metal passes the drawable it presented, alive for the call.
            let shown = unsafe { shown.as_ref() };
            let at = instant(shown.presentedTime());
            let mut presented = PRESENTED.lock().unwrap_or_else(PoisonError::into_inner);
            if presented.len() >= KEPT {
                presented.remove(0);
            }
            presented.push((
                layer,
                Presentation {
                    drawable: number,
                    at,
                },
            ));
        });
        // SAFETY: Metal copies the block, which owns only plain values and outlives no borrow.
        unsafe { drawable.addPresentedHandler(RcBlock::as_ptr(&handler)) };
    }

    /// `presentedTime`, in seconds on the media clock, as an `Instant`. Zero means the display
    /// skipped the drawable.
    fn instant(presented: f64) -> Option<Instant> {
        if !(presented.is_finite() && presented > 0.0) {
            return None;
        }
        // Both are seconds since the machine started, not counting sleep.
        let age = (CACurrentMediaTime() - presented).max(0.0);
        let now = Instant::now();
        Some(now.checked_sub(Duration::from_secs_f64(age)).unwrap_or(now))
    }
}
