// Touches for the Rust library: the view that holds the CAMetalLayer, and the pointer ids its
// touches are given.

import QuartzCore
import UIKit

/// A view whose layer is the CAMetalLayer the library draws in. It hands each touch, with its
/// id and phase, to `onTouch`, and detects a three-finger long press (1.5s, < 10pt movement) to
/// open the debug console without forwarding those touches as presses.
final class MetalView: UIView {
    override class var layerClass: AnyClass { CAMetalLayer.self }

    /// Called with a touch's pointer id, its `VELLUM_PHASE_` and its position in points.
    var onTouch: ((UInt32, UInt32, CGPoint) -> Void)?
    /// Called when a three-finger long press completes.
    var onOpenConsole: (() -> Void)?
    private var ids = TouchIds()
    private var activePoints: [ObjectIdentifier: CGPoint] = [:]
    private var hold = ThreeFingerHold()

    override init(frame: CGRect) {
        super.init(frame: frame)
        isMultipleTouchEnabled = true
    }

    required init?(coder: NSCoder) {
        super.init(coder: coder)
        isMultipleTouchEnabled = true
    }

    // One event per touch per callback: coalesced touches are not sent.
    override func touchesBegan(_ touches: Set<UITouch>, with event: UIEvent?) {
        if !hold.active && ids.count + touches.count >= 3 {
            // Cancel any 1 or 2 touches that arrived just before the third finger so none of the
            // three reach the client as a completed press.
            let cancelled = ids.drain()
            var initial: [(AnyHashable, CGPoint)] = []
            for (key, id) in cancelled {
                let point = activePoints.removeValue(forKey: key) ?? .zero
                onTouch?(id, UInt32(VELLUM_PHASE_CANCEL), point)
                initial.append((key, point))
            }
            for touch in touches {
                initial.append((ObjectIdentifier(touch), touch.location(in: self)))
            }
            hold.begin(initial) { [weak self] in self?.onOpenConsole?() }
            return
        }
        if hold.active {
            for touch in touches {
                hold.add(ObjectIdentifier(touch), at: touch.location(in: self))
            }
            return
        }
        for touch in touches {
            if let id = ids.begin(touch) {
                activePoints[ObjectIdentifier(touch)] = touch.location(in: self)
                send(touch, id, VELLUM_PHASE_DOWN)
            }
        }
    }

    override func touchesMoved(_ touches: Set<UITouch>, with event: UIEvent?) {
        if hold.active {
            for touch in touches {
                hold.move(ObjectIdentifier(touch), to: touch.location(in: self))
            }
            return
        }
        for touch in touches {
            if let id = ids.id(of: touch) {
                activePoints[ObjectIdentifier(touch)] = touch.location(in: self)
                send(touch, id, VELLUM_PHASE_MOVE)
            }
        }
    }

    override func touchesEnded(_ touches: Set<UITouch>, with event: UIEvent?) {
        if hold.active {
            for touch in touches {
                hold.end(ObjectIdentifier(touch))
            }
            return
        }
        for touch in touches {
            activePoints.removeValue(forKey: ObjectIdentifier(touch))
            if let id = ids.end(touch) { send(touch, id, VELLUM_PHASE_UP) }
        }
    }

    override func touchesCancelled(_ touches: Set<UITouch>, with event: UIEvent?) {
        if hold.active {
            for touch in touches {
                hold.end(ObjectIdentifier(touch))
            }
            return
        }
        for touch in touches {
            activePoints.removeValue(forKey: ObjectIdentifier(touch))
            if let id = ids.end(touch) { send(touch, id, VELLUM_PHASE_CANCEL) }
        }
    }

    #if DEBUG
        /// Drives the three-finger hold detector with three stationary synthetic touches for 1.6s.
        func simulateThreeFingerHold() {
            let synthetic: [(AnyHashable, CGPoint)] = [
                (1001, CGPoint(x: 100, y: 200)),
                (1002, CGPoint(x: 150, y: 200)),
                (1003, CGPoint(x: 200, y: 200)),
            ]
            hold.begin(synthetic) { [weak self] in self?.onOpenConsole?() }
            DispatchQueue.main.asyncAfter(deadline: .now() + 1.6) { [weak self] in
                for (id, _) in synthetic {
                    self?.hold.end(id)
                }
            }
        }
    #endif

    private func send(_ touch: UITouch, _ id: UInt32, _ phase: Int) {
        onTouch?(id, UInt32(phase), touch.location(in: self))
    }
}

/// Detects a 1.5-second three-finger hold where every finger stays within 10 points of its start.
private struct ThreeFingerHold {
    private static let holdSeconds: TimeInterval = 1.5
    private static let maxMovementPoints: CGFloat = 10.0

    private var starts: [AnyHashable: CGPoint] = [:]
    private var timer: DispatchWorkItem?
    var active = false

    mutating func begin(_ touches: [(AnyHashable, CGPoint)], onTrigger: @escaping () -> Void) {
        active = true
        for (id, point) in touches {
            starts[id] = point
        }
        cancelTimer()
        guard starts.count == 3 else { return }
        let work = DispatchWorkItem(block: onTrigger)
        timer = work
        DispatchQueue.main.asyncAfter(deadline: .now() + Self.holdSeconds, execute: work)
    }

    mutating func add(_ id: AnyHashable, at point: CGPoint) {
        starts[id] = point
        cancelTimer()
    }

    mutating func move(_ id: AnyHashable, to point: CGPoint) {
        guard let start = starts[id] else { return }
        if hypot(point.x - start.x, point.y - start.y) >= Self.maxMovementPoints {
            cancelTimer()
        }
    }

    mutating func end(_ id: AnyHashable) {
        cancelTimer()
        starts.removeValue(forKey: id)
        if starts.isEmpty {
            active = false
        }
    }

    private mutating func cancelTimer() {
        timer?.cancel()
        timer = nil
    }
}

/// The pointer id of each touch that is down: the lowest free id from 1 to 255 when it begins
/// (0 is the mouse's), kept until it ends or is cancelled.
struct TouchIds {
    private var ids: [ObjectIdentifier: UInt32] = [:]

    var count: Int { ids.count }

    /// Gives `touch` the lowest free id, or nil when all 255 are taken.
    mutating func begin(_ touch: UITouch) -> UInt32? {
        let taken = Set(ids.values)
        guard let id = (1...255).first(where: { !taken.contains(UInt32($0)) }) else {
            return nil
        }
        ids[ObjectIdentifier(touch)] = UInt32(id)
        return UInt32(id)
    }

    func id(of touch: UITouch) -> UInt32? {
        ids[ObjectIdentifier(touch)]
    }

    /// Frees the id of `touch` and returns it.
    mutating func end(_ touch: UITouch) -> UInt32? {
        ids.removeValue(forKey: ObjectIdentifier(touch))
    }

    /// Removes and returns all active touch ids.
    mutating func drain() -> [(ObjectIdentifier, UInt32)] {
        let all = Array(ids)
        ids.removeAll()
        return all
    }
}
