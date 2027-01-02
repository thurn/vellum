import AppKit
import MetalKit

enum Target: Equatable {
    case button(Int)
    case page(Int)
    case variation(Int)
    case speed, pause, ripple, intensity
}

extension VisualState {
    func target() -> Target? {
        if let i = hit() { return .button(i) }
        let p = pointer
        if abs(p.y - barY) < 28 {
            for i in 0..<3 where abs(p.x - tabX[i]) < 60 { return .page(i) }
            if abs(p.x - 1148) < 94 { return .intensity }
            if abs(p.x - 1289) < 32 { return .speed }
            if abs(p.x - 1365) < 26 { return .pause }
        }
        if mode == 0 {
            if abs(p.y - footerY) < 26 && abs(p.x - 720) < 120 { return .ripple }
        } else if abs(p.y - footerY) < 28 {
            for i in 0..<3 where abs(p.x - selectorX[i]) < 73 { return .variation(i) }
        }
        return nil
    }

    mutating func clearInteraction() {
        held = nil
        hover = [0, 0, 0]
        hold = [0, 0, 0]
        for i in 0..<3 { waves[i].removeAll(keepingCapacity: true) }
    }

    mutating func activate(_ target: Target) {
        switch target {
        case .page(let n):
            if n != mode {
                clearInteraction()
                mode = n
            }
        case .variation(let n):
            if mode != 0 && n != style { clearInteraction() }
            style = n
            frozen = false
            fire(n, 0.97, -0.052)
        case .speed: speed = (speed + 1) % 3
        case .intensity: calm.toggle()
        case .pause: frozen.toggle()
        case .ripple:
            frozen = false
            for i in visible { fire(i, 0.97, -0.052) }
        case .button(let i):
            style = i
            frozen = false
            held = i
            let p = local(i)
            fire(i, p.x, p.y)
        }
    }
}

final class Preview: MTKView, MTKViewDelegate {
    let renderer: Renderer
    var state = VisualState()
    var last = CACurrentMediaTime()
    var tracker: NSTrackingArea?

    init(_ rect: NSRect, _ renderer: Renderer) {
        self.renderer = renderer
        super.init(frame: rect, device: renderer.device)
        colorPixelFormat = .bgra8Unorm
        colorspace = colorSpace
        preferredFramesPerSecond = 60
        framebufferOnly = true
        delegate = self
        isPaused = false
    }
    required init(coder: NSCoder) { fatalError("Use init(_:_:).") }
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
    func update(_ event: NSEvent) {
        let p = convert(event.locationInWindow, from: nil)
        let y = p.y / bounds.height
        state.pointer = CGPoint(x: 1440 * p.x / bounds.width, y: 900 * (isFlipped ? y : 1 - y))
        (state.target() == nil ? NSCursor.arrow : NSCursor.pointingHand).set()
    }
    override func mouseEntered(with event: NSEvent) { update(event) }
    override func mouseMoved(with event: NSEvent) { update(event) }
    override func cursorUpdate(with event: NSEvent) { update(event) }
    override func mouseExited(with event: NSEvent) {
        state.pointer = CGPoint(x: -800, y: -200)
        NSCursor.arrow.set()
    }
    override func mouseDown(with event: NSEvent) {
        update(event)
        if let target = state.target() { state.activate(target) }
    }
    override func mouseDragged(with event: NSEvent) { update(event) }
    override func mouseUp(with event: NSEvent) {
        state.held = nil
        update(event)
    }
    override func keyDown(with event: NSEvent) {
        if event.isARepeat { return }
        switch event.keyCode {
        case 49, 36: state.activate(.ripple)
        case 123: state.activate(.page((state.mode + 2) % 3))
        case 124, 48: state.activate(.page((state.mode + 1) % 3))
        case 53: state.activate(.page(0))
        default:
            switch event.charactersIgnoringModifiers?.lowercased() {
            case "1": state.activate(.variation(0))
            case "2": state.activate(.variation(1))
            case "3": state.activate(.variation(2))
            case "c": state.activate(.intensity)
            case "p": state.activate(.pause)
            case "s": state.activate(.speed)
            default: super.keyDown(with: event)
            }
        }
    }
    func mtkView(_ view: MTKView, drawableSizeWillChange size: CGSize) {}
    func draw(in view: MTKView) {
        let now = CACurrentMediaTime()
        state.tick(min(Float(now - last), 0.067))
        last = now
        guard let drawable = currentDrawable else { return }
        renderer.draw(drawable.texture, state, drawable: drawable)
    }
}

final class Controller: NSObject, NSApplicationDelegate, NSWindowDelegate {
    let renderer: Renderer
    var window: NSWindow?
    init(_ renderer: Renderer) { self.renderer = renderer }
    func applicationDidFinishLaunching(_ note: Notification) {
        let menu = NSMenu()
        let mainItem = NSMenuItem()
        menu.addItem(mainItem)
        let fileMenu = NSMenu()
        fileMenu.addItem(
            withTitle: "Close Window", action: #selector(NSWindow.performClose(_:)), keyEquivalent: "w")
        fileMenu.addItem(
            withTitle: "Quit Nebula", action: #selector(NSApplication.terminate(_:)), keyEquivalent: "q")
        mainItem.submenu = fileMenu
        NSApplication.shared.mainMenu = menu
        let area = NSScreen.main?.visibleFrame.size ?? NSSize(width: 1440, height: 900)
        let w = min(1440, floor(min(area.width - 70, (area.height - 100) * 1.6) / 16) * 16)
        let rect = NSRect(x: 0, y: 0, width: w, height: w / 1.6)
        let win = NSWindow(
            contentRect: rect, styleMask: [.titled, .closable, .miniaturizable, .resizable],
            backing: .buffered, defer: false)
        win.delegate = self
        win.title = "Nebula"
        win.appearance = NSAppearance(named: .darkAqua)
        win.contentAspectRatio = NSSize(width: 16, height: 10)
        win.contentMinSize = NSSize(width: 768, height: 480)
        win.isReleasedWhenClosed = false
        let preview = Preview(rect, renderer)
        win.contentView = preview
        win.center()
        win.makeKeyAndOrderFront(nil)
        win.makeFirstResponder(preview)
        win.acceptsMouseMovedEvents = true
        window = win
        NSApplication.shared.activate(ignoringOtherApps: true)
    }
    func windowDidResignKey(_ notification: Notification) {
        if let preview = window?.contentView as? Preview { preview.state.held = nil }
    }
    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool { true }
}
func runApp(_ renderer: Renderer) {
    let app = NSApplication.shared
    let delegate = Controller(renderer)
    app.setActivationPolicy(.regular)
    app.delegate = delegate
    withExtendedLifetime(delegate) { app.run() }
}
