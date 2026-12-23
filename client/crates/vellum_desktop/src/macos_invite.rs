//! Receives `vellum://` links on macOS. Launch Services starts or wakes the app with a
//! `kAEGetURL` Apple event (event class and ID `GURL`) for each link of a scheme that
//! `CFBundleURLTypes` in `Info.plist` lists. The handler reads the link, the event's direct
//! object, and queues it (`invite::push`).
//!
//! The Apple event calls go through `msg_send!` because the typed bindings need the
//! `objc2-core-services` crate, which nothing else here uses.
#![expect(unsafe_code, reason = "Apple event handler registration through objc2")]

use objc2::rc::Retained;
use objc2::runtime::AnyObject;
use objc2::{MainThreadMarker, MainThreadOnly, class, define_class, msg_send, sel};
use objc2_foundation::{NSObject, NSString};

use crate::invite;

/// `kInternetEventClass` and `kAEGetURL`, the four characters `GURL`.
const GURL: u32 = u32::from_be_bytes(*b"GURL");
/// `keyDirectObject`, the four characters `----`.
const DIRECT_OBJECT: u32 = u32::from_be_bytes(*b"----");

define_class!(
    // SAFETY: `define_class!` declares an Objective-C subclass of `NSObject` with no
    // subclassing requirements, and `Handler` does not implement `Drop`.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "VellumDesktopInviteHandler"]
    struct Handler;

    impl Handler {
        // SAFETY: `handleURL:withReplyEvent:` is the signature `NSAppleEventManager` calls an
        // event handler with: `(NSAppleEventDescriptor *, NSAppleEventDescriptor *)`.
        #[unsafe(method(handleURL:withReplyEvent:))]
        fn handle_url(&self, event: &AnyObject, _reply: &AnyObject) {
            // SAFETY: `event` is an `NSAppleEventDescriptor`, which answers both messages.
            let link = unsafe {
                let direct: Option<Retained<AnyObject>> =
                    msg_send![event, paramDescriptorForKeyword: DIRECT_OBJECT];
                direct.and_then(|direct| {
                    let text: Option<Retained<NSString>> = msg_send![&*direct, stringValue];
                    text.map(|text| text.to_string())
                })
            };
            if let Some(link) = link {
                invite::push(&link);
            }
        }
    }
);

/// Registers the `kAEGetURL` handler for the rest of the process. Does nothing off the main
/// thread.
///
/// `main` calls this before anything runs the `AppKit` event loop. When a link starts the app,
/// `AppKit` dispatches its event before `applicationDidFinishLaunching:`, which is where winit
/// opens the window, and drops an event that has no handler. A link that arrives before the
/// window waits in the queue.
pub(crate) fn install() {
    let Some(mtm) = MainThreadMarker::new() else {
        return;
    };
    // SAFETY: `NSObject`'s `init` on a freshly allocated object.
    let handler: Retained<Handler> = unsafe { msg_send![Handler::alloc(mtm), init] };
    // SAFETY: the manager is the shared `NSAppleEventManager`, `handler` implements the selector
    // with the signature the manager calls, and the target is never released.
    unsafe {
        let manager: Retained<AnyObject> =
            msg_send![class!(NSAppleEventManager), sharedAppleEventManager];
        let _: () = msg_send![
            &*manager,
            setEventHandler: &*handler,
            andSelector: sel!(handleURL:withReplyEvent:),
            forEventClass: GURL,
            andEventID: GURL
        ];
    }
    // The manager does not retain its target, and an error alert can run AppKit's event loop
    // after the window has closed.
    std::mem::forget(handler);
}
