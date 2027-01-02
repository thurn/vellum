import AppKit
import MetalKit

final class LiveView: MTKView, MTKViewDelegate {
  let renderer: Renderer
  var state = Study()
  var last = CACurrentMediaTime()
  var tracker: NSTrackingArea?
  var changed: (() -> Void)?
  var dirty = true
  init(_ renderer: Renderer) {
    self.renderer = renderer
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
    state.pointer = Pt(
      Float(1440 * p.x / bounds.width),
      Float(900 * (isFlipped ? p.y : bounds.height - p.y) / bounds.height))
    switch state.hit(state.pointer) {
    case .field: NSCursor.iBeam.set()
    case nil: NSCursor.arrow.set()
    default: NSCursor.pointingHand.set()
    }
  }
  func notify() {
    dirty = true
    changed?()
  }
  override func mouseEntered(with event: NSEvent) { track(event) }
  override func mouseMoved(with event: NSEvent) { track(event) }
  override func cursorUpdate(with event: NSEvent) { track(event) }
  override func mouseExited(with event: NSEvent) {
    state.pointer = [-1000, -1000]
    NSCursor.arrow.set()
  }
  override func mouseDown(with event: NSEvent) {
    window?.makeFirstResponder(self)
    track(event)
    state.click()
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
      state.escape()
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
    let pages = Page.allCases
    switch event.keyCode {
    case 49: state.replay(event.modifierFlags.contains(.shift))
    case 123: state.show(pages[(state.page.rawValue + 3) % 4])
    case 124, 48: state.show(pages[(state.page.rawValue + 1) % 4])
    default:
      switch event.charactersIgnoringModifiers?.lowercased() {
      case "1", "2", "3", "4":
        if let n = Int(event.charactersIgnoringModifiers ?? "") { state.show(pages[n - 1]) }
      case "p": state.paused.toggle()
      case "c": state.calm.toggle()
      case "t": state.original.toggle()
      default: super.keyDown(with: event)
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
    renderer.draw(d.texture, state, drawable: d)
    dirty = false
  }
}

final class AppController: NSObject, NSApplicationDelegate, NSWindowDelegate {
  let renderer: Renderer
  var window: NSWindow!
  var canvas: LiveView!
  var layouts: NSSegmentedControl!, follow: NSButton!
  var replay: NSButton!, trim: NSButton!, pause: NSButton!, calmer: NSButton!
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
      contentRect: NSRect(x: 0, y: 0, width: w, height: w / 1.60 + 54),
      styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false
    )
    window = win
    win.isReleasedWhenClosed = false
    win.delegate = self
    win.title = "Nebula  ·  Nebula Menus"
    win.appearance = NSAppearance(named: .darkAqua)
    win.backgroundColor = color(0x161425)
    let container = win.contentView!
    canvas = LiveView(renderer)
    layouts = NSSegmentedControl(
      labels: Page.allCases.map(\.title), trackingMode: .selectOne, target: self,
      action: #selector(layoutChanged))
    follow = NSButton(
      checkboxWithTitle: "Preview match", target: self, action: #selector(toggleFollow))
    replay = NSButton(title: "Ripple", target: self, action: #selector(play))
    pause = NSButton(title: "Pause", target: self, action: #selector(togglePause))
    trim = NSButton(checkboxWithTitle: "Match trim", target: self, action: #selector(toggleTrim))
    calmer = NSButton(checkboxWithTitle: "50% calmer", target: self, action: #selector(intensity))
    layouts.toolTip = "Tab moves to the next scene."
    follow.toolTip = "Follow a menu press to the in-game mockup. Esc returns to the menu."
    replay.toolTip = "Space plays the primary response. Shift-Space plays the secondary."
    trim.toolTip = "T switches between the original Pulsar rim and a fine outline."
    calmer.toolTip = "C softens the light and the ripple."
    let bar = NSStackView(views: [layouts, replay, pause, follow, trim, calmer])
    bar.orientation = .horizontal
    bar.spacing = 12
    for element in [canvas as NSView, bar as NSView] {
      container.addSubview(element)
      element.translatesAutoresizingMaskIntoConstraints = false
    }
    NSLayoutConstraint.activate([
      canvas.centerXAnchor.constraint(equalTo: container.centerXAnchor),
      canvas.centerYAnchor.constraint(equalTo: container.centerYAnchor, constant: -27),
      canvas.widthAnchor.constraint(equalTo: canvas.heightAnchor, multiplier: 1.6),
      canvas.widthAnchor.constraint(lessThanOrEqualTo: container.widthAnchor),
      canvas.heightAnchor.constraint(lessThanOrEqualTo: container.heightAnchor, constant: -54),
      bar.centerXAnchor.constraint(equalTo: container.centerXAnchor),
      bar.centerYAnchor.constraint(equalTo: container.bottomAnchor, constant: -27),
      pause.widthAnchor.constraint(equalToConstant: 83),
    ])
    let fill = canvas.widthAnchor.constraint(equalTo: container.widthAnchor)
    fill.priority = .defaultHigh
    fill.isActive = true
    win.contentMinSize = NSSize(width: max(900, bar.fittingSize.width + 40), height: 510)
    canvas.changed = { [weak self] in self?.sync() }
    sync()
    win.center()
    win.makeKeyAndOrderFront(nil)
    win.makeFirstResponder(canvas)
    win.acceptsMouseMovedEvents = true
    NSApplication.shared.activate(ignoringOtherApps: true)
  }
  func sync() {
    let s = canvas.state
    layouts.selectedSegment = s.page.rawValue
    follow.state = s.follow ? .on : .off
    trim.isEnabled = !s.page.menu
    pause.title = s.paused ? "Resume" : "Pause"
    calmer.state = s.calm ? .on : .off
    trim.state = s.original ? .on : .off
    window.makeFirstResponder(canvas)
  }
  @objc func layoutChanged() {
    canvas.state.show(Page.allCases[layouts.selectedSegment])
    canvas.notify()
  }
  @objc func toggleFollow() {
    canvas.state.follow = follow.state == .on
    canvas.notify()
  }
  @objc func intensity() {
    canvas.state.calm = calmer.state == .on
    canvas.notify()
  }
  @objc func toggleTrim() {
    canvas.state.original = trim.state == .on
    canvas.notify()
  }
  @objc func play() {
    canvas.state.replay(false)
    canvas.notify()
  }
  @objc func togglePause() {
    canvas.state.paused.toggle()
    canvas.notify()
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
