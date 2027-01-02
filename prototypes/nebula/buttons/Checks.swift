import AppKit
import Metal

// Run this from the app executable with --check. No window is created.
func check(_ renderer: Renderer) throws {
    let target = renderer.target(1440, 900)
    func render(_ s: VisualState) -> Data {
        renderer.draw(target, s)
        return bytes(target)
    }
    func delta(_ lhs: Data, _ rhs: Data, _ box: Vec) -> Double {
        var difference = 0
        var count = 0
        for y in Int(box.y - box.w * 0.4)..<Int(box.y + box.w * 0.4) {
            let offset = y * 1440
            for x in Int(box.x - box.z * 0.4)..<Int(box.x + box.z * 0.4) {
                let first = (offset + x) * 4
                for i in first..<(first + 3) {
                    difference += abs(Int(lhs[i]) - Int(rhs[i]))
                    count += 1
                }
            }
        }
        return Double(difference) / Double(count)
    }
    var s = VisualState()
    s.pointer = CGPoint(x: 720, y: footerY)
    precondition(s.target() == .ripple)
    s.activate(.ripple)
    precondition(s.waves.allSatisfy { $0.count == 1 })
    s.activate(.speed)
    s.tick(0.5)
    precondition(s.time == 0.25)
    s.activate(.pause)
    s.tick(1)
    precondition(s.time == 0.25)
    s = VisualState()
    for mode in 0..<3 {
        s.pointer = CGPoint(x: tabX[mode], y: barY)
        precondition(s.target() == .page(mode))
        s.activate(.page(mode))
        for i in 0..<3 {
            if mode != 0 {
                s.pointer = CGPoint(x: selectorX[i], y: footerY)
                precondition(s.target() == .variation(i))
                s.activate(.variation(i))
                precondition(s.visible == [i])
            }
            s.clearInteraction()
            let box = s.box(i)
            s.pointer = CGPoint(x: CGFloat(box.x - box.z * 0.49), y: CGFloat(box.y - box.w * 0.48))
            precondition(s.target() == nil)
            s.pointer = CGPoint(x: CGFloat(box.x + box.w), y: CGFloat(box.y))
            precondition(s.target() == .button(i))
            s.time = 2.1
            let idle = render(s)
            precondition(s.calm)
            s.pointer = CGPoint(x: 1140, y: barY)
            precondition(s.target() == .intensity)
            s.activate(.intensity)
            let bright = render(s)
            precondition(!s.calm && delta(idle, bright, box) > 1)
            s.activate(.intensity)
            precondition(s.calm && render(s) == idle)
            s.pointer = CGPoint(x: CGFloat(box.x + box.w), y: CGFloat(box.y))
            s.time = 2.58
            let drift = delta(idle, render(s), box)
            precondition(drift > 1)
            s.activate(.button(i))
            precondition(s.held == i && abs(s.waves[i][0].x - 1) < 0.001)
            s.tick(0.23)
            var baseline = s
            baseline.waves[i].removeAll()
            let lens = delta(render(s), render(baseline), box)
            precondition(lens > 1)
            s.pointer = CGPoint(x: CGFloat(box.x - box.w), y: CGFloat(box.y))
            s.activate(.button(i))
            precondition(s.waves[i].last!.x < -0.99)
            s.held = nil
            s.tick(3)
            baseline = s
            baseline.waves[i].removeAll()
            precondition(render(s) == render(baseline), "Press did not settle")
            print(modes[mode], styles[i], "passed for press, drift, lens and recovery")
        }
    }
    let press = VisualState()
    var paused = press
    paused.activate(.pause)
    let image = render(paused)
    paused.tick(1.5)
    precondition(render(paused) == image)
    print("Passed all checks on", renderer.device.name)
}
