import AppKit
import MetalKit

final class LiveView: MTKView, MTKViewDelegate {
    let renderer: Renderer
    var state = PreviewState()
    var last = CACurrentMediaTime()
    var tracker: NSTrackingArea?
    var changed: (() -> Void)?
    var originalHeld = false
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
        state.size = Point(Float(bounds.width), Float(bounds.height))
        state.pointer = Point(Float(p.x), Float(isFlipped ? p.y : bounds.height - p.y))
        (state.hot == nil ? NSCursor.arrow : NSCursor.pointingHand).set()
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
        if !originalHeld {
            state.click()
            notify()
        }
    }
    override func mouseDragged(with event: NSEvent) { track(event) }
    override func mouseUp(with event: NSEvent) {
        state.held = nil
        track(event)
    }
    override func flagsChanged(with event: NSEvent) {
        originalHeld = event.modifierFlags.contains(.option) && state.mode != .custom
        dirty = true
    }
    func go(_ mode: Mode) {
        state.clear()
        state.mode = mode
        state.original = false
        originalHeld = false
        notify()
    }
    func choose(_ i: Int) {
        if i < 0 && (state.mode == .custom || state.mode == .compare) { go(.panel) }
        if state.mode == .compare && i >= 0 { go(.panel) }
        state.clear()
        state.original = i < 0
        if i >= 0 { state.style = i }
        notify()
    }
    func repeatPress() {
        state.together()
        notify()
    }
    override func keyDown(with event: NSEvent) {
        if event.isARepeat { return }
        switch event.keyCode {
        case 49, 36: repeatPress()
        case 123: choose((state.style + 2) % 3)
        case 124: choose((state.style + 1) % 3)
        case 48: go(Mode(rawValue: (state.mode.rawValue + 1) % 4)!)
        case 53: go(.compare)
        default:
            switch event.charactersIgnoringModifiers?.lowercased() {
            case "0": choose(-1)
            case "1": choose(0)
            case "2": choose(1)
            case "3": choose(2)
            case "c":
                if !state.original {
                    state.calm.toggle()
                    notify()
                }
            case "p":
                state.paused.toggle()
                notify()
            case "s":
                state.half.toggle()
                notify()
            default: super.keyDown(with: event)
            }
        }
    }
    func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) { dirty = true }
    func draw(in view: MTKView) {
        let now = CACurrentMediaTime()
        defer { last = now }
        state.size = [Float(bounds.width), Float(bounds.height)]
        guard state.size.x > 0 && state.size.y > 0 else { return }
        state.advance(min(Float(now - last), 0.067))
        var shot = state
        shot.original = shot.original || originalHeld
        if !dirty && (shot.paused || shot.original) { return }
        guard let d = currentDrawable else { return }
        renderer.draw(d.texture, shot, drawable: d)
        dirty = false
    }
}

final class AppController: NSObject, NSApplicationDelegate, NSWindowDelegate {
    let renderer: Renderer
    var window: NSWindow!
    var canvas: LiveView!
    var layouts: NSSegmentedControl!, styles: NSSegmentedControl!
    var replay: NSButton!, slow: NSButton!, pause: NSButton!, calmer: NSButton!
    init(_ renderer: Renderer) { self.renderer = renderer }
    func applicationDidFinishLaunching(_ notification: Notification) {
        let menu = NSMenu()
        let root = NSMenuItem()
        menu.addItem(root)
        let appMenu = NSMenu()
        appMenu.addItem(
            withTitle: "Close Window", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w")
        appMenu.addItem(
            withTitle: "Quit Nebula Multiplayer", action: #selector(NSApplication.terminate(_:)),
            keyEquivalent: "q")
        root.submenu = appMenu
        NSApplication.shared.mainMenu = menu
        let screen = NSScreen.main?.visibleFrame.size ?? NSSize(width: 1440, height: 900)
        let w = floor(min(1620, screen.width - 52, (screen.height - 140) * 1.73))
        let win = NSWindow(
            contentRect: NSRect(x: 0, y: 0, width: w, height: w / 1.73 + 54),
            styleMask: [.titled, .closable, .miniaturizable, .resizable], backing: .buffered, defer: false)
        window = win
        win.isReleasedWhenClosed = false
        win.delegate = self
        win.title = "Nebula  ·  Multiplayer"
        win.appearance = NSAppearance(named: .darkAqua)
        win.backgroundColor = color(0x161425)
        let container = win.contentView!
        canvas = LiveView(renderer)
        layouts = NSSegmentedControl(
            labels: Mode.allCases.map { $0.title }, trackingMode: .selectOne, target: self,
            action: #selector(layoutChanged))
        styles = NSSegmentedControl(
            labels: ["Original"] + variants, trackingMode: .selectOne, target: self,
            action: #selector(styleChanged))
        replay = NSButton(title: "Ripple", target: self, action: #selector(play))
        pause = NSButton(title: "Pause", target: self, action: #selector(togglePause))
        slow = NSButton(checkboxWithTitle: "½ speed", target: self, action: #selector(speed))
        calmer = NSButton(checkboxWithTitle: "50% calmer", target: self, action: #selector(intensity))
        calmer.toolTip = "C toggles softer lighting and simpler corners. Speed is independent."
        replay.toolTip = "Space"
        pause.toolTip = "P"
        slow.toolTip = "S"
        layouts.toolTip = "Tab cycles through the views."
        styles.toolTip =
            "Use 1, 2 or 3 for the variants. Hold Option to see the original on the desktop or screenshot."
        let bar = NSStackView(views: [layouts, styles, calmer, replay, pause, slow])
        bar.orientation = .horizontal
        bar.spacing = 10
        bar.setCustomSpacing(15, after: layouts)
        bar.setCustomSpacing(16, after: styles)
        for element in [canvas as NSView, bar as NSView] {
            container.addSubview(element)
            element.translatesAutoresizingMaskIntoConstraints = false
        }
        NSLayoutConstraint.activate([
            canvas.leadingAnchor.constraint(equalTo: container.leadingAnchor),
            canvas.trailingAnchor.constraint(equalTo: container.trailingAnchor),
            canvas.topAnchor.constraint(equalTo: container.topAnchor),
            canvas.bottomAnchor.constraint(equalTo: container.bottomAnchor, constant: -54),
            bar.centerXAnchor.constraint(equalTo: container.centerXAnchor),
            bar.centerYAnchor.constraint(equalTo: container.bottomAnchor, constant: -27),
            pause.widthAnchor.constraint(equalToConstant: 83),
        ])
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
        styles.setEnabled(s.mode != .custom, forSegment: 0)
        styles.selectedSegment = s.mode == .compare ? -1 : (s.original ? 0 : s.style + 1)
        layouts.selectedSegment = s.mode.rawValue
        replay.isEnabled = !s.original
        pause.title = s.paused ? "Resume" : "Pause"
        calmer.state = s.calm ? .on : .off
        calmer.isEnabled = !s.original
        slow.state = s.half ? .on : .off
        window.makeFirstResponder(canvas)
    }
    @objc func layoutChanged() { canvas.go(Mode(rawValue: layouts.selectedSegment)!) }
    @objc func styleChanged() { canvas.choose(styles.selectedSegment - 1) }
    @objc func play() { canvas.repeatPress() }
    @objc func intensity() {
        canvas.state.calm = calmer.state == .on
        canvas.notify()
    }
    @objc func speed() {
        canvas.state.half = slow.state == .on
        canvas.notify()
    }
    @objc func togglePause() {
        canvas.state.paused.toggle()
        canvas.notify()
    }
    func windowDidResignKey(_ notification: Notification) {
        canvas.state.held = nil
        canvas.originalHeld = false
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
