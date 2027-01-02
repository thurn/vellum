import AppKit

typealias V = SIMD4<Float>
typealias Pt = SIMD2<Float>
let centers: [Float] = [241, 478, 715]
let names = ["Matching points", "Mixed shapes", "Clipped corners"]
let pages = ["Compare", "In play", "Opening hand", "Side by side"]

struct Control {
    let index: Int, caption: String, secondary: Bool, shape: Int, box: V
    var center: Pt { Pt(box.x, box.y) }
    func local(_ point: Pt) -> Pt { (point - center) / box.w }
    func contains(_ point: Pt) -> Bool {
        // A corner press belongs to the same action for every silhouette.
        // The full rectangular targets leave the gap between actions clear.
        let delta = point - center
        return abs(delta.x) <= box.z / 2 && abs(delta.y) <= box.w / 2
    }
}
struct Frame {
    var box, options, screen, view, cursor: V
    var events: (V, V, V, V)
}
struct PairState {
    var page = 0, layout = 0
    var original = true, calm = false, paused = false
    var clock: Float = 1.4
    var pointer: Pt = [-500, -500]
    var down: Int?
    var wave = Array(repeating: [V](), count: 12)
    var hover = [Float](repeating: 0, count: 12)
    var held = [Float](repeating: 0, count: 12)
    var controls: [Control] {
        var all = [Control]()
        func pair(_ row: Int, _ stacked: Bool, _ center: Pt, _ w: Float, _ h: Float, _ gap: Float) {
            let drift = stacked ? Pt(0, (gap + h) / 2) : Pt((gap + w) / 2, 0)
            for i in 0...1 {
                let second = i == 0
                let mid = center + (second ? -drift : drift)
                let shape = row == 2 ? 1 : (row == 1 && second ? 0 : 2)
                let index = row * 4 + (stacked ? 0 : 2) + i
                let label =
                    stacked && page != 2
                    ? (second ? "Decline" : "Take Action") : (second ? "Mulligan" : "Keep 7")
                all.append(
                    Control(
                        index: index, caption: label, secondary: second, shape: shape,
                        box: V(mid.x, mid.y, w, h)))
            }
        }
        switch page {
        case 1, 2: pair(layout, true, [1276, 760], 250, 48, 10)
        case 3: pair(layout, false, [720, 747], 258, 58, 12)
        default:
            for row in 0..<3 {
                pair(row, true, [514, centers[row]], 277, 62, 13)
                pair(row, false, [1056, centers[row]], 277, 62, 13)
            }
        }
        return all
    }
    mutating func show(_ newPage: Int, _ row: Int) {
        let prior = clock
        let point = pointer
        let trim = original
        let reduced = calm
        let stopped = paused
        self = PairState()
        page = newPage
        layout = row
        clock = prior
        pointer = point
        original = trim
        calm = reduced
        paused = stopped
    }
    mutating func press(_ i: Int, _ point: Pt) {
        paused = false
        wave[i].append([point.x, point.y, clock, 0])
        if wave[i].count > 4 { wave[i].removeFirst() }
    }
    mutating func click() {
        if let c = controls.first(where: { $0.contains(pointer) }) {
            down = c.index
            press(c.index, c.local(pointer))
        }
    }
    mutating func replay(_ second: Bool) {
        for c in controls where c.secondary == second {
            press(c.index, Pt(second ? -1.18 : 1.24, 0.05))
        }
    }
    mutating func tick(_ dt: Float) {
        guard !paused else { return }
        clock += dt
        let hot = controls.first(where: { $0.contains(pointer) })?.index
        for i in 0..<12 {
            hover[i] += ((i == hot ? 1 : 0) - hover[i]) * (1 - exp(-dt * 15))
            held[i] += ((i == down ? 1 : 0) - held[i]) * (1 - exp(-dt * 26))
        }
    }
    func frame(_ c: Control, _ width: Int) -> Frame {
        let i = c.index
        var events = Array(repeating: V(0, 0, 10, 0), count: 4)
        var dip: Float = 0
        for (n, e) in wave[i].enumerated() {
            let age = clock - e.z
            events[n] = [e.x, e.y, age, 0]
            if age > 0 && age < 0.55 { dip += 0.029 * sin(age * 19) * exp(-age * 8.3) }
        }
        let scale = 1 + (calm ? 0.5 : 1) * (0.013 * hover[i] - 0.021 * held[i] - min(dip, 0.025))
        let p = c.local(pointer)
        return Frame(
            box: c.box, options: [Float(c.shape), c.secondary ? 1 : 0, original ? 1 : 0, calm ? 1 : 0],
            screen: [1440, 900, 0, c.box.z / c.box.w / 4.46], view: [clock, 2, hover[i], held[i]],
            cursor: [p.x, p.y, scale, 1440 / Float(width)], events: (events[0], events[1], events[2], events[3])
        )
    }
}
