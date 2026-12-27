// The view controller of The client's iOS host: one MetalView and a CADisplayLink that asks the
// Rust library for a frame on every tick while the library wants frames.

import CoreFoundation
import QuartzCore
import UIKit

final class TableController: UIViewController {
    private var app: OpaquePointer?
    private var link: CADisplayLink?
    private var foregrounded = true
    private var active = false
    /// The frame rate last asked of the display link, from the library's wake.
    private var hz: Float = 0
    /// The one-shot timer that unpauses the display link at the library's wake time.
    private var timer: DispatchSourceTimer?
    /// The surface last passed, so that a layout that changes nothing passes nothing.
    private var passed: (width: UInt32, height: UInt32, scale: Float, insets: UIEdgeInsets)?
    /// The native text view over the focused field.
    let textEntry = TextEntry()
    /// The height in points of the keyboard over the view's bottom, or 0 while it is down. Passed
    /// separately from `safeAreaInsets` via `vellum_client_keyboard` so menus shorten above the
    /// keyboard without shrinking their scale.
    private var keyboard: CGFloat = 0
    /// The bundled release serial (`CFBundleVersion`) when this build should check AltStore
    /// Classic / SideStore for updates, or 0 for fixture/stand-in/unversioned runs.
    private var altStoreSerial: UInt64 = 0

    // The table fills the screen. Info.plist's UIStatusBarHidden alone no longer hides it.
    override var prefersStatusBarHidden: Bool { true }

    override func loadView() {
        let view = MetalView()
        view.onTouch = { [weak self] id, phase, point in self?.touch(id, phase, point) }
        view.onOpenConsole = { [weak self] in self?.openConsole() }
        view.addSubview(textEntry.view)
        textEntry.onText = { [weak self] text in self?.text(text) }
        textEntry.onEnter = { [weak self] in self?.enter() }
        self.view = view
    }

    override func viewDidLoad() {
        super.viewDidLoad()
        let environment = ProcessInfo.processInfo.environment
        let bundle = Bundle.main
        let buildNumber = (bundle.object(forInfoDictionaryKey: "CFBundleVersion") as? String)
            .flatMap(UInt64.init) ?? 0
        let marketingVersion = bundle.object(forInfoDictionaryKey: "CFBundleShortVersionString") as? String
        // pack_ios gives releases a matching 1.0.<serial> version. Local builds use 1.0 and 1.
        let releaseSerial = marketingVersion == "1.0.\(buildNumber)" ? buildNumber : 0
        // The recording to replay, which `just client ios-smoke` and `ios-device` name. With
        // none, the app plays a live game.
        let fixture = environment["VELLUM_CLIENT_FIXTURE"]
        // Debug builds only: the agent that answers the player's decisions in an unattended
        // run, with optional deck, opponent and seed.
        #if DEBUG
            let standIn = environment["VELLUM_CLIENT_STAND_IN"]
            let standInDeck = environment["VELLUM_CLIENT_STAND_IN_DECK"]
            let standInOpponent = environment["VELLUM_CLIENT_STAND_IN_OPPONENT"]
            let standInSeed = environment["VELLUM_CLIENT_STAND_IN_SEED"].flatMap(UInt64.init) ?? 0
        #else
            let standIn: String? = nil
            let standInDeck: String? = nil
            let standInOpponent: String? = nil
            let standInSeed: UInt64 = 0
        #endif
        let documents = FileManager.default.urls(for: .documentDirectory, in: .userDomainMask)[0]
        let recoveryReason = detectRecoveryReason(in: documents, environment: environment)
        let context = Unmanaged.passUnretained(self).toOpaque()
        app = withOptionalCString(fixture) { fixture in
            withOptionalCString(standIn) { standIn in
                withOptionalCString(standInDeck) { standInDeck in
                    withOptionalCString(standInOpponent) { standInOpponent in
                        withOptionalCString(recoveryReason) { recoveryReason in
                            deviceModel().withCString { model in
                                documents.path.withCString { dir in
                                    var config = VellumConfig(
                                        size: UInt32(MemoryLayout<VellumConfig>.size),
                                        fixture: fixture, data_dir: dir, stand_in: standIn,
                                        stand_in_deck: standInDeck, stand_in_opponent: standInOpponent,
                                        stand_in_seed: standInSeed,
                                        display_hz: Float(UIScreen.main.maximumFramesPerSecond),
                                        wake: { context, _ in
                                            // Any thread: ask for a frame soon, on the main
                                            // thread. The controller lives as long as the app.
                                            guard let context else { return }
                                            let controller = Unmanaged<TableController>.fromOpaque(context)
                                                .takeUnretainedValue()
                                            DispatchQueue.main.async { controller.resume() }
                                        },
                                        context: context,
                                        mode: UInt32(VELLUM_MODE_MOBILE), version_dir: nil, handoff: nil,
                                        handoff_len: 0, wake_generation: 0, channel: nil, host_commit: nil,
                                        host_interface: UInt32(
                                            VELLUM_INTERFACE_MAJOR << 16 | VELLUM_INTERFACE_MINOR),
                                        launch_wait_ms: 0, host_ms: 0, recovery_reason: recoveryReason,
                                        device_model: model,
                                        memory_bytes: ProcessInfo.processInfo.physicalMemory,
                                        native_text_entry: 1)
                                    return vellum_client_new_with_release_serial(
                                        &config, releaseSerial)
                                }
                            }
                        }
                    }
                }
            }
        }
        if let app, let language = Locale.preferredLanguages.first {
            language.withCString { _ = vellum_client_language(app, $0) }
        }
        if releaseSerial > 0 && fixture == nil && standIn == nil {
            altStoreSerial = releaseSerial
            checkForAltStoreUpdate()
        }
        recordPhoneLaunch(in: documents)
        reduceMotionChanged()
        thermalStateChanged()
        let link = CADisplayLink(target: self, selector: #selector(tick))
        active = UIApplication.shared.applicationState == .active
        link.isPaused = !active
        link.add(to: .main, forMode: .common)
        self.link = link
        let center = NotificationCenter.default
        center.addObserver(
            self, selector: #selector(reduceMotionChanged),
            name: UIAccessibility.reduceMotionStatusDidChangeNotification, object: nil)
        center.addObserver(
            self, selector: #selector(background),
            name: UIApplication.didEnterBackgroundNotification, object: nil)
        center.addObserver(
            self, selector: #selector(foreground),
            name: UIApplication.willEnterForegroundNotification, object: nil)
        center.addObserver(
            self, selector: #selector(thermalStateChangedOffMain),
            name: ProcessInfo.thermalStateDidChangeNotification, object: nil)
        center.addObserver(
            self, selector: #selector(lowMemory),
            name: UIApplication.didReceiveMemoryWarningNotification, object: nil)
        center.addObserver(
            self, selector: #selector(resignActive),
            name: UIApplication.willResignActiveNotification, object: nil)
        center.addObserver(
            self, selector: #selector(becomeActive),
            name: UIApplication.didBecomeActiveNotification, object: nil)
        center.addObserver(
            self, selector: #selector(keyboardChanged),
            name: UIResponder.keyboardWillChangeFrameNotification, object: nil)
        center.addObserver(
            self, selector: #selector(keyboardChanged),
            name: UIResponder.keyboardWillHideNotification, object: nil)
        #if DEBUG
            observeTestNotifications(context: context)
        #endif
    }

    /// Launch-time recovery check: enters recovery mode when requested, when `recovery.json`
    /// exists, or when the last launch ended uncleanly within one minute while a game was in
    /// progress.
    private func detectRecoveryReason(in documents: URL, environment: [String: String]) -> String? {
        if environment["VELLUM_CLIENT_RECOVERY"] == "1"
            || CommandLine.arguments.contains("--recovery")
        {
            return "asked"
        }
        let marker = documents.appendingPathComponent("recovery.json")
        if FileManager.default.fileExists(atPath: marker.path) {
            if let data = try? Data(contentsOf: marker),
                let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
                let reason = json["reason"] as? String, !reason.isEmpty
            {
                return reason
            }
            return "asked"
        }
        let gameInProgress = documents.appendingPathComponent("game-in-progress")
        let launches = documents.appendingPathComponent("update/launches.json")
        if FileManager.default.fileExists(atPath: gameInProgress.path),
            let data = try? Data(contentsOf: launches),
            let json = try? JSONSerialization.jsonObject(with: data) as? [String: Any],
            let list = json["launches"] as? [[String: Any]],
            let last = list.last,
            (last["ran"] as? Bool) == false
        {
            return "crash-loop"
        }
        return nil
    }

    /// Records the start of a launch in `update/launches.json` (`ran: false`) and marks it steady
    /// (`ran: true`) after 60 seconds so an unclean exit within one minute while a game is in
    /// progress triggers `crash-loop` on the next launch.
    private func recordPhoneLaunch(in documents: URL) {
        writeLaunchSteady(in: documents, ran: false)
        DispatchQueue.main.asyncAfter(deadline: .now() + 60) { [weak self] in
            self?.writeLaunchSteady(in: documents, ran: true)
        }
    }

    private func writeLaunchSteady(in documents: URL, ran: Bool) {
        let dir = documents.appendingPathComponent("update", isDirectory: true)
        try? FileManager.default.createDirectory(at: dir, withIntermediateDirectories: true)
        let launches = dir.appendingPathComponent("launches.json")
        let payload = "{\"launches\":[{\"ran\":\(ran ? "true" : "false")}]}\n"
        try? payload.write(to: launches, atomically: true, encoding: .utf8)
    }

    override func viewDidLayoutSubviews() {
        super.viewDidLayoutSubviews()
        attach()
    }

    override func viewSafeAreaInsetsDidChange() {
        super.viewSafeAreaInsetsDidChange()
        attach()
    }

    /// Passes the layer at the view's size in pixels and its safe area in points. Rotating
    /// passes a new size for the same layer.
    private func attach() {
        guard let app, foregrounded else { return }
        let layer = view.layer as! CAMetalLayer
        let scale = view.window?.screen.nativeScale ?? UIScreen.main.nativeScale
        layer.contentsScale = scale
        let insets = view.safeAreaInsets
        let width = UInt32(view.bounds.width * scale)
        let height = UInt32(view.bounds.height * scale)
        if let passed, passed.width == width, passed.height == height,
            passed.scale == Float(scale), passed.insets == insets
        {
            return
        }
        passed = (width, height, Float(scale), insets)
        resume()
        vellum_client_surface(
            app, Unmanaged.passUnretained(layer).toOpaque(), width, height, Float(scale),
            VellumInsets(
                top: Float(insets.top), right: Float(insets.right),
                bottom: Float(insets.bottom), left: Float(insets.left)))
    }

    private func touch(_ id: UInt32, _ phase: UInt32, _ point: CGPoint) {
        guard let app else { return }
        resume()
        vellum_client_pointer(
            app,
            VellumPointer(
                id: id, kind: UInt32(VELLUM_POINTER_TOUCH), phase: phase, x: Float(point.x),
                y: Float(point.y), button: UInt32(VELLUM_BUTTON_PRIMARY), wheel_x: 0, wheel_y: 0,
                modifiers: 0))
    }

    private func openConsole() {
        guard let app else { return }
        resume()
        vellum_client_open_console(app)
    }

    /// The edited field's whole new contents, typed on the keyboard.
    private func text(_ text: String) {
        guard let app else { return }
        resume()
        _ = text.withCString { vellum_client_text(app, $0) }
    }

    /// A `vellum://j/<code>` link the system opened the app with. The client shows its code in
    /// the Multiplayer page's Join game field.
    func invite(_ link: URL) {
        guard let app else { return }
        resume()
        _ = link.absoluteString.withCString { vellum_client_invite(app, $0) }
    }

    /// Return on the keyboard, as the Enter key's press and release.
    private func enter() {
        guard let app else { return }
        resume()
        for phase in [VELLUM_KEY_DOWN, VELLUM_KEY_UP] {
            vellum_client_key(
                app, VellumKey(code: UInt32(VELLUM_KEY_ENTER), phase: UInt32(phase), modifiers: 0))
        }
    }

    @objc private func keyboardChanged(_ notification: Notification) {
        guard active else { return }
        let height =
            notification.name == UIResponder.keyboardWillHideNotification
            ? 0 : TableController.keyboardHeight(notification, in: view)
        guard height != keyboard else { return }
        keyboard = height
        guard let app else { return }
        resume()
        _ = vellum_client_keyboard(app, Float(height))
    }

    @objc private func tick(_ link: CADisplayLink) {
        guard let app, foregrounded, active else {
            link.isPaused = true
            return
        }
        let now = UInt64(CACurrentMediaTime() * 1e9)
        let wake = vellum_client_frame(app, now)
        var request = VellumRequest()
        while vellum_client_next_request(app, &request) {
            perform(request)
        }
        if wake.hz > 0, wake.hz != hz {
            hz = wake.hz
            link.preferredFrameRateRange = CAFrameRateRange(
                minimum: wake.hz, maximum: wake.hz, preferred: wake.hz)
        }
        schedule(wake, now: now)
    }

    /// Pauses the display link until the library's next wake: for good when it wants no
    /// frame, or until a timer at its time. A time within the next tick keeps the link running,
    /// since a timer could not wake it sooner.
    private func schedule(_ wake: VellumWake, now: UInt64) {
        guard foregrounded, active, let link else { return }
        switch Int(wake.kind) {
        case VELLUM_WAKE_NEVER:
            link.isPaused = true
        case VELLUM_WAKE_AT:
            let interval = UInt64(1e9 / Double(max(hz, 1)))
            guard wake.at > now + interval else { return }
            link.isPaused = true
            let timer = DispatchSource.makeTimerSource(queue: .main)
            timer.schedule(deadline: .now() + .nanoseconds(Int(wake.at - now)))
            timer.setEventHandler { [weak self] in self?.resume() }
            timer.resume()
            self.timer = timer
        default:
            break
        }
    }

    /// A wake from Rust or a scheduled timer can arrive while the app is inactive.
    func resume() {
        guard foregrounded, active else { return }
        timer?.cancel()
        timer = nil
        link?.isPaused = false
    }

    private func pause() {
        timer?.cancel()
        timer = nil
        link?.isPaused = true
    }

    @objc private func resignActive() {
        active = false
        pause()
    }

    @objc private func becomeActive() {
        active = true
        attach()
        resume()
    }

    @objc private func background() {
        foregrounded = false
        passed = nil
        if let app {
            vellum_client_lifecycle(app, UInt32(VELLUM_SUSPENDED))
            vellum_client_surface_lost(app)
            #if DEBUG
                logHostEvent("surface-lost")
            #endif
        }
        pause()
    }

    @objc private func foreground() {
        foregrounded = true
        guard let app else { return }
        vellum_client_lifecycle(app, UInt32(VELLUM_RESUMED))
        attach()
        resume()
        checkForAltStoreUpdate()
    }

    private func checkForAltStoreUpdate() {
        guard altStoreSerial > 0 else { return }
        AltStoreUpdate.check(currentSerial: altStoreSerial) { [weak self] url in
            guard let self, let app = self.app else { return }
            withOptionalCString(url) { _ = vellum_client_update_available(app, $0) }
            self.resume()
        }
    }

    @objc private func reduceMotionChanged() {
        guard let app else { return }
        vellum_client_reduce_motion(app, UIAccessibility.isReduceMotionEnabled)
        resume()
    }

    /// The notification may come on any thread, and the library is called on the main one.
    @objc private func thermalStateChangedOffMain() {
        DispatchQueue.main.async { [weak self] in self?.thermalStateChanged() }
    }

    /// Reports the thermal state, which analytics events carry.
    private func thermalStateChanged() {
        guard let app else { return }
        let state: UInt32
        switch ProcessInfo.processInfo.thermalState {
        case .nominal: state = UInt32(VELLUM_THERMAL_NOMINAL)
        case .fair: state = UInt32(VELLUM_THERMAL_FAIR)
        case .serious: state = UInt32(VELLUM_THERMAL_SERIOUS)
        case .critical: state = UInt32(VELLUM_THERMAL_CRITICAL)
        @unknown default: state = UInt32(VELLUM_THERMAL_CRITICAL)
        }
        vellum_client_lifecycle(app, state)
    }

    @objc private func lowMemory() {
        guard let app else { return }
        vellum_client_lifecycle(app, UInt32(VELLUM_LOW_MEMORY))
        resume()
    }

    #if DEBUG
        // The simulator cannot raise a UIKit memory warning through simctl. These notifications
        // let the headless smoke drive the same handlers as UIKit and the Rust request queue.
        private func observeTestNotifications(context: UnsafeMutableRawPointer) {
            let center = CFNotificationCenterGetDarwinNotifyCenter()
            for name in ["memory-warning", "share", "share-text", "haptic", "open-url", "three-finger-hold"] {
                CFNotificationCenterAddObserver(
                    center, context,
                    { _, observer, name, _, _ in
                        guard let observer, let name else { return }
                        let controller = Unmanaged<TableController>.fromOpaque(observer)
                            .takeUnretainedValue()
                        let event = String((name.rawValue as String).split(separator: ".").last ?? "")
                        DispatchQueue.main.async {
                            if event == "memory-warning" {
                                controller.lowMemory()
                            } else if event == "three-finger-hold" {
                                (controller.view as? MetalView)?.simulateThreeFingerHold()
                            } else {
                                controller.simulateRequest(event)
                            }
                        }
                    },
                    "com.playvellum.test.\(name)" as CFString, nil, .deliverImmediately)
            }
        }
    #endif
}

/// Calls `body` with `string` as a C string, or with nil when there is none.
/// The hardware identifier, such as "iPhone15,2" (utsname.machine). The simulator reports the
/// Mac's processor there, so it names the device it simulates instead.
private func deviceModel() -> String {
    if let simulated = ProcessInfo.processInfo.environment["SIMULATOR_MODEL_IDENTIFIER"] {
        return simulated
    }
    var system = utsname()
    uname(&system)
    return withUnsafeBytes(of: &system.machine) { bytes in
        String(decoding: bytes.prefix { $0 != 0 }, as: UTF8.self)
    }
}

private func withOptionalCString<Result>(
    _ string: String?, _ body: (UnsafePointer<CChar>?) -> Result
) -> Result {
    guard let string else { return body(nil) }
    return string.withCString { body($0) }
}
