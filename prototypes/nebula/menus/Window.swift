import AppKit
import MetalKit

final class LiveView: MTKView, MTKViewDelegate {
  let view: GalleryView
  var gallery = Gallery()
  var state: Study {
    get { gallery.state }
    set { gallery.state = newValue }
  }
  var last = CACurrentMediaTime()
  var tracker: NSTrackingArea?
  var dirty = true
  init(_ renderer: Renderer) {
    self.view = GalleryView(renderer)
    super.init(frame: .zero, device: renderer.device)
    colorPixelFormat = .bgra8Unorm
    colorspace = colorSpace
    preferredFramesPerSecond = 60
    framebufferOnly = true
    delegate = self
    isPaused = false
  }
  required init(coder: NSCoder) { fatalError("Use init(_:) instead.") }
  override var acceptsFirstResponder: Bool { true }
  override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }

  override func updateTrackingAreas() {
    super.updateTrackingAreas()
    if let t = tracker { removeTrackingArea(t) }
    let t = NSTrackingArea(
      rect: .zero,
      options: [
        .mouseMoved, .mouseEnteredAndExited, .activeInKeyWindow,
        .inVisibleRect, .cursorUpdate,
      ], owner: self, userInfo: nil)
    addTrackingArea(t)
    tracker = t
  }
  func track(_ event: NSEvent) {
    let p = convert(event.locationInWindow, from: nil)
    gallery.point(
      CGPoint(
        x: 1440 * p.x / bounds.width,
        y: 900 * (isFlipped ? p.y : bounds.height - p.y) / bounds.height))
    dirty = true
    if gallery.action != nil {
      NSCursor.pointingHand.set()
      return
    }
    switch state.hit(state.pointer) {
    case .field: NSCursor.iBeam.set()
    case nil: NSCursor.arrow.set()
    default: NSCursor.pointingHand.set()
    }
  }
  func notify() {
    dirty = true
    window?.title =
      gallery.expanded
      ? "Nebula  ·  \(GalleryScreen.all[gallery.index].title)  ·  Esc returns to the gallery"
      : "Nebula  ·  Screen gallery"
  }
  override func mouseEntered(with event: NSEvent) { track(event) }
  override func mouseMoved(with event: NSEvent) { track(event) }
  override func cursorUpdate(with event: NSEvent) { track(event) }
  override func mouseExited(with event: NSEvent) {
    gallery.point(CGPoint(x: -500, y: -500))
    dirty = true
    NSCursor.arrow.set()
  }
  override func mouseDown(with event: NSEvent) {
    window?.makeFirstResponder(self)
    track(event)
    gallery.click()
    notify()
  }
  override func mouseDragged(with event: NSEvent) { track(event) }
  override func mouseUp(with event: NSEvent) {
    state.down = nil
    track(event)
  }
  override func performKeyEquivalent(with event: NSEvent) -> Bool {
    if state.focused && event.modifierFlags.contains(.command) {
      switch event.charactersIgnoringModifiers?.lowercased() {
      case "v":
        if let code = NSPasteboard.general.string(forType: .string) {
          state.setText(code.trimmingCharacters(in: .whitespacesAndNewlines))
          notify()
        }
        return true
      default: break
      }
    }
    return super.performKeyEquivalent(with: event)
  }
  override func keyDown(with event: NSEvent) {
    if event.keyCode == 53 {
      gallery.escape()
      notify()
      return
    }
    if event.keyCode == 36 || event.keyCode == 76 {
      state.enter()
      notify()
      return
    }
    if state.focused {
      switch event.keyCode {
      case 51, 117:
        if event.modifierFlags.contains(.command) {
          state.setText("")
        } else {
          state.setText(String(state.invite.dropLast()))
        }
      case 48: state.focused = false
      default:
        if !event.modifierFlags.contains(.command), let chars = event.characters,
          chars.unicodeScalars.allSatisfy({ !CharacterSet.controlCharacters.contains($0) })
        {
          state.setText(state.invite + chars)
        }
      }
      notify()
      return
    }
    if event.isARepeat { return }
    switch event.keyCode {
    case 49: state.replay(event.modifierFlags.contains(.shift))
    case 126: gallery.choose(gallery.index - 1)
    case 125: gallery.choose(gallery.index + 1)
    case 123: gallery.nextState(-1)
    case 124: gallery.nextState(1)
    case 48: gallery.nextState(event.modifierFlags.contains(.shift) ? -1 : 1)
    default:
      let key = event.charactersIgnoringModifiers?.lowercased() ?? ""
      switch key {
      case "p": state.paused.toggle()
      case "f": gallery.focus()
      default:
        if let n = Int(key) {
          gallery.choose(n == 0 ? 9 : n - 1)
        } else {
          super.keyDown(with: event)
        }
      }
    }
    notify()
  }
  func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) { dirty = true }
  func draw(in view: MTKView) {
    let now = CACurrentMediaTime()
    defer { last = now }
    if state.paused && !dirty { return }
    let before = state.page
    state.tick(min(Float(now - last), 0.067))
    if before != state.page { notify() }
    guard let d = currentDrawable else { return }
    self.view.draw(d.texture, gallery, drawable: d)
    dirty = false
  }
}

final class AppController: NSObject, NSApplicationDelegate, NSWindowDelegate {
  let renderer: Renderer
  var window: NSWindow!
  var canvas: LiveView!
  init(_ renderer: Renderer) { self.renderer = renderer }
  func applicationDidFinishLaunching(_ notification: Notification) {
    let menu = NSMenu()
    let root = NSMenuItem()
    menu.addItem(root)
    let appMenu = NSMenu()
    appMenu.addItem(
      withTitle: "Close Window", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w")
    appMenu.addItem(
      withTitle: "Quit Nebula Menus", action: #selector(NSApplication.terminate(_:)),
      keyEquivalent: "q")
    root.submenu = appMenu
    NSApplication.shared.mainMenu = menu
    let screen = NSScreen.main?.visibleFrame.size ?? NSSize(width: 1440, height: 900)
    let w = floor(min(1620, screen.width - 52, (screen.height - 140) * 1.60))
    let win = NSWindow(
      contentRect: NSRect(x: 0, y: 0, width: w, height: w / 1.60),
      styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false
    )
    window = win
    win.isReleasedWhenClosed = false
    win.delegate = self
    win.appearance = NSAppearance(named: .darkAqua)
    win.backgroundColor = color(0x161425)
    let container = win.contentView!
    canvas = LiveView(renderer)
    container.addSubview(canvas)
    canvas.translatesAutoresizingMaskIntoConstraints = false
    NSLayoutConstraint.activate([
      canvas.centerXAnchor.constraint(equalTo: container.centerXAnchor),
      canvas.centerYAnchor.constraint(equalTo: container.centerYAnchor),
      canvas.widthAnchor.constraint(equalTo: canvas.heightAnchor, multiplier: 1.6),
      canvas.widthAnchor.constraint(lessThanOrEqualTo: container.widthAnchor),
      canvas.heightAnchor.constraint(lessThanOrEqualTo: container.heightAnchor),
    ])
    let fill = canvas.widthAnchor.constraint(equalTo: container.widthAnchor)
    fill.priority = .defaultHigh
    fill.isActive = true
    win.contentMinSize = NSSize(width: 960, height: 600)
    canvas.notify()
    win.center()
    win.makeKeyAndOrderFront(nil)
    win.makeFirstResponder(canvas)
    win.acceptsMouseMovedEvents = true
    NSApplication.shared.activate(ignoringOtherApps: true)
  }
  func windowDidResignKey(_ notification: Notification) {
    canvas.state.down = nil
    canvas.dirty = true
  }
  func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}
func preview(_ renderer: Renderer) {
  let app = NSApplication.shared
  let delegate = AppController(renderer)
  app.setActivationPolicy(.regular)
  app.delegate = delegate
  withExtendedLifetime(delegate) { app.run() }
}
