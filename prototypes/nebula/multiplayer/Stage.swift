import AppKit
import MetalKit

typealias V = SIMD4<Float>
typealias Point = SIMD2<Float>
let variants = ["Veil", "Eclipse", "Pulsar"]
enum Mode: Int, CaseIterable {
    case custom, desktop, panel, compare
    var title: String { ["Nebula", "Desktop", "Panel", "Compare"][rawValue] }
    var pixelSize: Point {
        switch self {
        case .custom: return [2880, 1800]
        case .desktop: return [3456, 2232]
        case .panel, .compare: return [1296, 1758]
        }
    }
    var host: V {
        switch self {
        case .custom: return [2050, 586, 1012, 156]
        case .desktop: return [1728.5, 574, 1054, 88]
        case .panel, .compare: return [652, 550.4, 924, 137.6]
        }
    }
    // The two reference screens have different sizes for the same control.
    func radius(_ style: Int, _ calm: Bool) -> Float {
        if style != 0 && !calm { return 0 }
        switch self {
        case .desktop: return 15 / host.w
        case .panel, .compare: return 27 / host.w
        case .custom: return 0.2
        }
    }
    var treatment: Float {
        switch self {
        case .custom: return 0
        case .desktop: return 2
        case .panel, .compare: return 1
        }
    }
    var titleHeight: Float { self == .compare ? 156 : 0 }
    var pixels: Point { [pixelSize.x * (self == .compare ? 3 : 1), pixelSize.y + titleHeight] }
}

struct Uniforms {
    var box = V.zero
    var screen = V.zero
    var view = V.zero
    var finish = V.zero
    var cursor = V.zero
    var events = (V.zero, V.zero, V.zero, V.zero)
}

struct Placement {
    var origin: Point, size: Point, style: Int
    func inScreen(_ p: Point, _ view: Mode) -> Point { (p - origin) / size * view.pixelSize }
    func world(_ p: Point, _ view: Mode) -> Point { origin + p / view.pixelSize * size }
    func relative(_ p: Point, _ view: Mode) -> Point {
        let box = view.host
        return (inScreen(p, view) - Point(box.x, box.y)) / box.w
    }
    func contains(_ p: Point, _ mode: Mode, _ calm: Bool) -> Bool {
        let b = mode.host
        let q = relative(p, mode)
        let x = abs(q.x) - b.z * 0.5 / b.w
        let y = abs(q.y) - 0.5
        if x > 0 || y > 0 { return false }
        let radius = mode.radius(style, calm)
        if radius > 0 { return hypot(max(0, x + radius), max(0, y + radius)) <= radius }
        switch style {
        case 1: return x + y <= -0.19
        default: return x + 0.7 * y <= -0.32
        }
    }
}
struct PreviewState {
    var mode: Mode = .compare
    var style = 0
    var calm = true
    var size: Point = [1440, 900]
    var time: Float = 1.5
    var paused = false, half = false, original = false
    var pointer: Point = [-1000, -1000]
    var held: Int?
    var hover: [Float] = [0, 0, 0]
    var hold: [Float] = [0, 0, 0]
    var waves = Array(repeating: [V](), count: 3)
    var places: [Placement] {
        let count: Float = mode == .compare ? 3 : 1
        let cell = mode.pixelSize
        let scale = min(size.x / (cell.x * count), size.y / (cell.y + mode.titleHeight))
        let extent = cell * scale
        let y = max(0, (size.y - extent.y + mode.titleHeight * scale) * 0.5)
        let left = (size.x - extent.x * count) * 0.5
        return (0..<Int(count)).map { i in
            Placement(origin: Point(left + Float(i) * extent.x, y), size: extent, style: count == 3 ? i : style)
        }
    }
    var hot: Placement? { original ? nil : places.first { $0.contains(pointer, mode, calm) } }
    mutating func press(_ i: Int, _ location: Point) {
        waves[i].append(V(location.x, location.y, time, 0))
        if waves[i].count > 4 { waves[i].removeFirst() }
        paused = false
    }
    mutating func click() {
        guard let p = hot else { return }
        held = p.style
        press(p.style, p.relative(pointer, mode))
    }
    mutating func together(_ side: Float = 1) {
        if original { return }
        let x = side * mode.host.z / mode.host.w * 0.228
        for p in places { press(p.style, Point(x, -0.035)) }
    }
    mutating func clear() {
        held = nil
        hover = [0, 0, 0]
        hold = [0, 0, 0]
        waves = Array(repeating: [], count: 3)
    }
    mutating func advance(_ dt: Float) {
        if paused { return }
        time += dt * (half ? 0.5 : 1)
        let on = hot?.style
        for i in 0..<3 {
            hover[i] += ((on == i ? 1 : 0) - hover[i]) * (1 - exp(-dt * 10))
            hold[i] += ((held == i ? 1 : 0) - hold[i]) * (1 - exp(-dt * 23))
        }
    }
    func uniforms(_ p: Placement) -> Uniforms {
        let i = p.style
        let b = mode.host
        let rel = p.relative(pointer, mode)
        var events = Array(repeating: V(0, 0, 10, 0), count: 4)
        var dip: Float = 0
        for (j, wave) in waves[i].enumerated() {
            let age = time - wave.z
            events[j] = V(wave.x, wave.y, age, 0)
            if age > 0 && age < 0.5 { dip += 0.029 * sin(age * 19) * exp(-age * 8.3) }
        }
        let energy: Float = calm ? 0.5 : 1
        let scale = 1 + energy * (0.016 * hover[i] - 0.026 * hold[i] - min(dip, 0.026))
        let source = mode.pixelSize
        return Uniforms(
            box: b, screen: V(source.x, source.y, mode.treatment, b.z / b.w / 4.46),
            view: V(time, original ? -1 : Float(i), hover[i], hold[i]),
            finish: V(energy, mode.radius(i, calm), 0, 0),
            cursor: V(rel.x, rel.y, scale, source.x / p.size.x),
            events: (events[0], events[1], events[2], events[3]))
    }
}
