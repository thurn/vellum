//! `AppKit` owns editing and selection while a field is focused. The library draws its
//! background and placeholder, and receives the full value after each native edit.
#![expect(
    unsafe_code,
    reason = "AppKit delegate methods and responder actions through objc2"
)]

use std::cell::RefCell;

use objc2::rc::Retained;
use objc2::runtime::{ProtocolObject, Sel};
use objc2::{DefinedClass, MainThreadMarker, MainThreadOnly, Message, define_class, msg_send, sel};
use objc2_app_kit::{
    NSApplication, NSAutoresizingMaskOptions, NSBorderType, NSColor, NSControl,
    NSControlTextEditingDelegate, NSEventModifierFlags, NSFocusRingType, NSFont, NSMenu,
    NSMenuItem, NSScrollView, NSTextDelegate, NSTextField, NSTextFieldDelegate, NSTextView,
    NSTextViewDelegate, NSView,
};
use objc2_foundation::{
    NSNotification, NSObject, NSObjectProtocol, NSPoint, NSRect, NSSize, NSString,
};
use winit::event_loop::EventLoopProxy;

use crate::client::Client;
use crate::events::{Event, UserEvent};
use crate::ffi::{
    VELLUM_KEY_DOWN, VELLUM_KEY_ENTER, VELLUM_KEY_ESCAPE, VELLUM_KEY_TAB, VELLUM_KEY_UP,
    VELLUM_SHIFT, VELLUM_TEXT_ENTRY_MULTILINE, VellumKey,
};
use crate::requests::{Request, TextLayout};

impl TextLayout {
    fn multiline(self) -> bool {
        self.flags & VELLUM_TEXT_ENTRY_MULTILINE != 0
    }

    fn font_tenths(self) -> u32 {
        (self.flags >> 8) & 0xffff
    }

    fn font_size(self) -> f64 {
        f64::from(self.font_tenths()) / 10.0
    }

    fn frame(self, height: f64, flipped: bool) -> NSRect {
        // winit's content view is already flipped. A standard NSView counts from the bottom.
        let size = NSSize::new(self.width.into(), self.height.into());
        let top = f64::from(self.y);
        let y = if flipped {
            top
        } else {
            height - top - size.height
        };
        NSRect::new(NSPoint::new(self.x.into(), y), size)
    }
}

fn command(selector: Sel, multiline: bool) -> Option<VellumKey> {
    let (code, modifiers) = if selector == sel!(insertTab:) {
        (VELLUM_KEY_TAB, 0)
    } else if selector == sel!(insertBacktab:) {
        (VELLUM_KEY_TAB, VELLUM_SHIFT)
    } else if selector == sel!(cancelOperation:) {
        (VELLUM_KEY_ESCAPE, 0)
    } else if !multiline && selector == sel!(insertNewline:) {
        (VELLUM_KEY_ENTER, 0)
    } else {
        return None;
    };
    Some(VellumKey {
        code,
        modifiers,
        phase: VELLUM_KEY_DOWN,
    })
}

// A delegate call can arrive inside another AppKit call. Queue input for the window loop
// so the delegate never borrows a client or holds a pointer into a replaceable library.
struct Callbacks {
    proxy: EventLoopProxy<UserEvent>,
    pending: RefCell<Vec<Event>>,
}

impl Callbacks {
    fn send(&self, event: Event) {
        let mut pending = self.pending.borrow_mut();
        pending.push(event);
        if pending.len() == 1 {
            drop(pending);
            let _ = self.proxy.send_event(UserEvent::Wake);
        }
    }

    fn handle(&self, selector: Sel, multiline: bool) -> bool {
        let Some(key) = command(selector, multiline) else {
            return false;
        };
        self.send(Event::Key(key));
        self.send(Event::Key(VellumKey {
            phase: VELLUM_KEY_UP,
            ..key
        }));
        true
    }
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements. AppKit calls the delegate on the main thread.
    #[unsafe(super(NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "VellumDesktopTextDelegate"]
    #[ivars = Callbacks]
    struct Delegate;

    unsafe impl NSObjectProtocol for Delegate {}
    unsafe impl NSTextFieldDelegate for Delegate {}

    unsafe impl NSControlTextEditingDelegate for Delegate {
        #[unsafe(method(controlTextDidChange:))]
        fn field_changed(&self, notice: &NSNotification) {
            if let Some(sender) = notice.object()
                && let Some(field) = sender.downcast_ref::<NSTextField>()
            {
                self.ivars()
                    .send(Event::Text(field.stringValue().to_string()));
            }
        }

        #[unsafe(method(control:textView:doCommandBySelector:))]
        fn field_command(&self, _field: &NSControl, _editor: &NSTextView, selector: Sel) -> bool {
            self.ivars().handle(selector, false)
        }
    }

    unsafe impl NSTextDelegate for Delegate {
        #[unsafe(method(textDidChange:))]
        fn text_changed(&self, notice: &NSNotification) {
            if let Some(sender) = notice.object()
                && let Some(view) = sender.downcast_ref::<NSTextView>()
            {
                self.ivars().send(Event::Text(view.string().to_string()));
            }
        }
    }

    unsafe impl NSTextViewDelegate for Delegate {
        #[unsafe(method(textView:doCommandBySelector:))]
        fn view_command(&self, _view: &NSTextView, selector: Sel) -> bool {
            self.ivars().handle(selector, true)
        }
    }
);

/// winit installs only the application menu. Supply the standard editing key equivalents
/// while a control is active. `AppKit` resolves each action through the first responder.
struct Shortcuts {
    menu: Retained<NSMenu>,
    items: Vec<Retained<NSMenuItem>>,
}

impl Shortcuts {
    fn install(mtm: MainThreadMarker) -> Option<Self> {
        let menu = NSApplication::sharedApplication(mtm)
            .mainMenu()?
            .itemAtIndex(0)?
            .submenu()?;
        let mut items = Vec::new();
        for (key, action) in [
            ("z", sel!(undo:)),
            ("z", sel!(redo:)),
            ("x", sel!(cut:)),
            ("c", sel!(copy:)),
            ("v", sel!(paste:)),
            ("a", sel!(selectAll:)),
        ] {
            // SAFETY: these are standard responder actions with a single sender argument.
            let item = unsafe {
                menu.addItemWithTitle_action_keyEquivalent(
                    &NSString::from_str(""),
                    Some(action),
                    &NSString::from_str(key),
                )
            };
            if action == sel!(redo:) {
                item.setKeyEquivalentModifierMask(
                    NSEventModifierFlags::Command | NSEventModifierFlags::Shift,
                );
            }
            item.setHidden(true);
            item.setAllowsKeyEquivalentWhenHidden(true);
            items.push(item);
        }
        Some(Self { menu, items })
    }
}

impl Drop for Shortcuts {
    fn drop(&mut self) {
        for item in &self.items {
            self.menu.removeItem(item);
        }
    }
}

enum Control {
    Single(Retained<NSTextField>),
    Multi(Retained<NSScrollView>, Retained<NSTextView>),
}

impl Control {
    fn view(&self) -> &NSView {
        match self {
            Self::Single(field) => field,
            Self::Multi(scroll, _) => scroll,
        }
    }

    fn set_font(&self, size: f64) {
        let font = NSFont::systemFontOfSize(size);
        match self {
            Self::Single(field) => {
                field.setFont(Some(&font));
                if let Some(editor) = field.currentEditor() {
                    editor.setFont(Some(&font));
                }
            }
            Self::Multi(_, view) => view.setFont(Some(&font)),
        }
    }

    fn single(frame: NSRect, text: &NSString, color: &NSColor, mtm: MainThreadMarker) -> Self {
        let field = NSTextField::initWithFrame(NSTextField::alloc(mtm), frame);
        field.setBordered(false);
        field.setBezeled(false);
        field.setDrawsBackground(false);
        field.setFocusRingType(NSFocusRingType::None);
        field.setEditable(true);
        field.setUsesSingleLineMode(true);
        if let Some(cell) = field.cell() {
            cell.setScrollable(true);
            cell.setAllowsUndo(true);
        }
        field.setTextColor(Some(color));
        field.setStringValue(text);
        Self::Single(field)
    }

    fn multi(frame: NSRect, text: &NSString, color: &NSColor, mtm: MainThreadMarker) -> Self {
        let scroll = NSScrollView::initWithFrame(NSScrollView::alloc(mtm), frame);
        scroll.setBorderType(NSBorderType::NoBorder);
        scroll.setDrawsBackground(false);
        scroll.setHasVerticalScroller(true);
        scroll.setAutohidesScrollers(true);
        let size = scroll.contentSize();
        let view =
            NSTextView::initWithFrame(NSTextView::alloc(mtm), NSRect::new(NSPoint::ZERO, size));
        view.setDrawsBackground(false);
        view.setRichText(false);
        view.setAllowsUndo(true);
        view.setAutomaticQuoteSubstitutionEnabled(false);
        view.setVerticallyResizable(true);
        view.setHorizontallyResizable(false);
        view.setMinSize(NSSize::new(0.0, size.height));
        view.setMaxSize(NSSize::new(f64::MAX, f64::MAX));
        view.setAutoresizingMask(NSAutoresizingMaskOptions::ViewWidthSizable);
        // SAFETY: the view owns its default text system for the entire call.
        if let Some(container) = unsafe { view.textContainer() } {
            container.setWidthTracksTextView(true);
            container.setLineFragmentPadding(0.0);
        }
        view.setString(text);
        view.setTextColor(Some(color));
        view.setInsertionPointColor(Some(color));
        scroll.setDocumentView(Some(&view));
        Self::Multi(scroll, view)
    }
}

struct Editor {
    layout: TextLayout,
    control: Control,
    delegate: Retained<Delegate>,
    _shortcuts: Option<Shortcuts>,
}

/// The control is a sibling above `MetalView`. Only its own bounds intercept clicks, so
/// winit still delivers clicks elsewhere and the library can end or move focus.
pub struct Overlay {
    content: Retained<NSView>,
    active: Option<Editor>,
}

impl Overlay {
    pub fn new(content: &NSView) -> Self {
        Self {
            content: content.retain(),
            active: None,
        }
    }

    pub fn handle(&mut self, request: &Request, proxy: &EventLoopProxy<UserEvent>) -> bool {
        match request {
            Request::BeginTextEntry(layout, value) => self.begin(*layout, value, proxy),
            Request::UpdateTextEntry(layout) => {
                if let Some(editor) = &mut self.active {
                    if layout.font_tenths() != editor.layout.font_tenths() {
                        editor.control.set_font(layout.font_size());
                    }
                    editor.layout = *layout;
                    self.fit();
                }
            }
            Request::EndTextEntry => self.end(),
            _ => return false,
        }
        true
    }

    pub fn flush(&self, client: &mut Client) {
        if let Some(editor) = &self.active {
            let pending = editor.delegate.ivars().pending.take();
            for event in pending {
                client.send(event);
            }
        }
    }

    fn frame(&self, layout: TextLayout) -> NSRect {
        layout.frame(self.content.bounds().size.height, self.content.isFlipped())
    }

    pub fn fit(&self) {
        if let Some(editor) = &self.active {
            editor.control.view().setFrame(self.frame(editor.layout));
            if let Control::Multi(scroll, view) = &editor.control {
                view.setMinSize(NSSize::new(0.0, scroll.contentSize().height));
            }
        }
    }

    fn begin(&mut self, layout: TextLayout, value: &str, proxy: &EventLoopProxy<UserEvent>) {
        self.end();
        let Some(window) = self.content.window() else {
            return;
        };
        let mtm = self.content.mtm();
        let frame = self.frame(layout);
        // AMETHYST_TEXT in data/design-tokens.json.
        let color = NSColor::colorWithSRGBRed_green_blue_alpha(
            244.0 / 255.0,
            242.0 / 255.0,
            250.0 / 255.0,
            1.0,
        );
        let text = NSString::from_str(value);
        // Install the delegate only after setting the initial value. A replacement from
        // the library must never come back as a user edit.
        let control = if layout.multiline() {
            Control::multi(frame, &text, &color, mtm)
        } else {
            Control::single(frame, &text, &color, mtm)
        };
        control.set_font(layout.font_size());
        self.content.addSubview(control.view());
        let delegate = Delegate::alloc(mtm).set_ivars(Callbacks {
            proxy: proxy.clone(),
            pending: RefCell::default(),
        });
        // SAFETY: NSObject's init on a freshly allocated delegate.
        let delegate: Retained<Delegate> = unsafe { msg_send![super(delegate), init] };
        match &control {
            Control::Single(field) => {
                // SAFETY: Editor retains the delegate until the field is removed.
                unsafe { field.setDelegate(Some(ProtocolObject::from_ref(&*delegate))) };
                window.makeFirstResponder(Some(field));
                if let Some(editor) = field.currentEditor()
                    && let Some(view) = editor.downcast_ref::<NSTextView>()
                {
                    view.setInsertionPointColor(Some(&color));
                    view.setAllowsUndo(true);
                }
            }
            Control::Multi(_, view) => {
                view.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
                window.makeFirstResponder(Some(view));
            }
        }
        self.active = Some(Editor {
            layout,
            control,
            delegate,
            _shortcuts: Shortcuts::install(mtm),
        });
    }

    pub fn end(&mut self) {
        if let Some(editor) = self.active.take() {
            if let Some(window) = self.content.window() {
                window.makeFirstResponder(Some(&self.content));
            }
            editor.control.view().removeFromSuperview();
        }
    }
}

impl Drop for Overlay {
    fn drop(&mut self) {
        self.end();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn layout(flags: u32) -> TextLayout {
        TextLayout {
            x: 15.5,
            y: 24.5,
            width: 200.0,
            height: 32.0,
            flags,
        }
    }

    #[test]
    fn the_control_stays_at_the_same_distance_from_the_top_after_a_resize() {
        let layout = layout(0);
        let size = NSSize::new(200.0, 32.0);
        assert_eq!(
            layout.frame(300.0, false),
            NSRect::new(NSPoint::new(15.5, 243.5), size)
        );
        assert_eq!(
            layout.frame(400.0, false),
            NSRect::new(NSPoint::new(15.5, 343.5), size)
        );
        assert_eq!(
            layout.frame(400.0, true),
            NSRect::new(NSPoint::new(15.5, 24.5), size)
        );
    }

    #[test]
    fn only_the_multiline_bit_and_the_font_tenths_affect_the_control() {
        let multi = layout(0xff00_00ff | (163 << 8));
        assert!(multi.multiline());
        assert!((multi.font_size() - 16.3).abs() < f64::EPSILON);
        assert!(!layout(0x10fe).multiline());
    }

    #[test]
    fn only_form_commands_leave_the_native_editor() {
        for multiline in [false, true] {
            for (selector, code, modifiers) in [
                (sel!(insertTab:), VELLUM_KEY_TAB, 0),
                (sel!(insertBacktab:), VELLUM_KEY_TAB, VELLUM_SHIFT),
                (sel!(cancelOperation:), VELLUM_KEY_ESCAPE, 0),
            ] {
                assert_eq!(
                    command(selector, multiline),
                    Some(VellumKey {
                        code,
                        modifiers,
                        phase: VELLUM_KEY_DOWN
                    })
                );
            }
            for selector in [
                sel!(undo:),
                sel!(deleteToBeginningOfLine:),
                sel!(moveToEndOfParagraph:),
            ] {
                assert_eq!(command(selector, multiline), None);
            }
        }
        assert_eq!(command(sel!(insertNewline:), true), None);
        assert_eq!(
            command(sel!(insertNewline:), false),
            Some(VellumKey {
                code: VELLUM_KEY_ENTER,
                modifiers: 0,
                phase: VELLUM_KEY_DOWN
            })
        );
    }
}
