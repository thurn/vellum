import AppKit
import MetalKit

// Offscreen exports use the interactive renderer and its normal press handler.
let args = CommandLine.arguments

func bytes(_ t: MTLTexture) -> Data {
    var d = Data(count: t.width * t.height * 4)
    d.withUnsafeMutableBytes { data in
        t.getBytes(
            data.baseAddress!, bytesPerRow: t.width * 4, from: MTLRegionMake2D(0, 0, t.width, t.height),
            mipmapLevel: 0)
    }
    return d
}
func png(_ t: MTLTexture, _ path: String) throws {
    let im = CGImage(
        width: t.width, height: t.height, bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: t.width * 4,
        space: colorSpace, bitmapInfo: CGBitmapInfo(rawValue: bitmap),
        provider: CGDataProvider(data: bytes(t) as CFData)!,
        decode: nil, shouldInterpolate: true, intent: .defaultIntent)!
    let image = NSBitmapImageRep(cgImage: im)
    try image.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}

func movie(_ renderer: Renderer, loop: Bool) {
    let fps = loop ? 25 : 60
    let width = loop ? 1296 : 1920
    let height = loop ? 638 : 1200
    let out = renderer.target(width, height)
    var s = PreviewState()
    s.size = Point(Float(width), Float(height))
    var entered = 0
    func cut(_ frame: Int, _ mode: Mode, _ style: Int) {
        s.clear()
        s.mode = mode
        s.style = style
        s.pointer = [-1000, -1000]
        s.half = false
        entered = frame
    }
    let duration = loop ? 5 : 21
    for frame in 0..<(fps * duration) {
        autoreleasepool {
            if loop {
                s.half = true
                if frame == 10 { s.together() }
                if frame == 70 { s.together(-1) }
            } else {
                switch frame {
                case 0: cut(frame, .compare, 0)
                case 4 * fps: cut(frame, .custom, 0)
                case 7 * fps: cut(frame, .custom, 1)
                case 10 * fps: cut(frame, .custom, 2)
                case 13 * fps: cut(frame, .desktop, 0)
                case 15 * fps: cut(frame, .desktop, 1)
                case 17 * fps: cut(frame, .desktop, 2)
                case 19 * fps: cut(frame, .compare, 0)
                default: break
                }
                let dt = frame - entered
                if s.mode == .compare {
                    if dt == 29 { s.together() }
                    if dt == 136 { s.together(-1) }
                } else {
                    let elapsed = Float(dt) / Float(fps)
                    let b = s.mode.host
                    if elapsed >= 0.47 && elapsed <= 1.04 {
                        let dx: Float = s.style == 1 ? -0.26 : 0.241
                        let slide = max(0, min(1, (elapsed - 0.63) / 0.25))
                        let q = Point(b.x + dx * b.z + b.w * slide * 0.22, b.y + b.w * 0.04)
                        s.pointer = s.places[0].world(q, s.mode)
                        if dt == 38 {
                            s.click()
                            precondition(s.held == s.style)
                        }
                        if dt == 54 { s.held = nil }
                    } else {
                        s.pointer = [-1000, -1000]
                    }
                }
            }
            s.advance(1 / Float(fps))
            renderer.draw(out, s)
            FileHandle.standardOutput.write(bytes(out))
        }
    }
}
func validate(_ renderer: Renderer) {
    let w = 1440
    let h = 900
    let out = renderer.target(w, h)
    func shot(_ state: PreviewState) -> Data {
        renderer.draw(out, state)
        return bytes(out)
    }
    for mode in Mode.allCases {
        for style in 0..<3 {
            var s = PreviewState()
            s.mode = mode
            s.style = style
            let place = s.places.first(where: { $0.style == style })!
            let b = mode.host
            // The corner inset is in the new rectangle and outside the old pill.
            let inset = 0.083 * b.w
            let corner = place.world(Point(b.x - b.z / 2 + inset, b.y - b.w / 2 + inset), mode)
            precondition(s.calm && place.contains(corner, mode, true))
            precondition(place.contains(corner, mode, false) == (style == 0))
            let before = shot(s)
            s.paused = true
            let frozenTime = s.time
            s.calm = false
            let bright = shot(s)
            s.advance(0.4)
            precondition(s.time == frozenTime && shot(s) == bright && bright != before)
            s.calm = true
            precondition(shot(s) == before)
            s.paused = false
            s.pointer = place.world(Point(b.x + 0.225 * b.z, b.y), mode)
            s.click()
            precondition(s.held == style && abs(s.waves[style].last!.x - 0.225 * b.z / b.w) < 0.001)
            s.advance(0.22)
            let disturbed = shot(s)
            var full = s
            full.calm = false
            let fullPress = shot(full)
            full.waves[style] = []
            precondition(fullPress != disturbed && fullPress != shot(full))
            var baseline = s
            baseline.waves[style] = []
            let undisturbed = shot(baseline)
            precondition(disturbed != undisturbed)
            let center = place.world(Point(b.x, b.y), mode)
            let safety = Point(b.z / 2 + 0.81 * b.w, b.w * 1.25) * place.size / mode.pixelSize
            let cut = Int(center.y - safety.y) * w * 4
            let bottom = Int(center.y + safety.y) * w * 4
            precondition(disturbed.prefix(cut) == undisturbed.prefix(cut))
            precondition(disturbed.suffix(from: bottom) == undisturbed.suffix(from: bottom))
            if mode != .custom && mode != .compare {
                var original = s
                original.original = true
                let source = shot(original)
                precondition(source != disturbed && source.prefix(cut) == before.prefix(cut))
                precondition(source.suffix(from: bottom) == before.suffix(from: bottom))
                original.time += 1
                precondition(shot(original) == source)
            }
            s.held = nil
            s.advance(2.4)
            baseline = s
            baseline.waves[style] = []
            precondition(shot(s) == shot(baseline))
            s.pointer = place.world(Point(b.x, b.y + b.w), mode)
            s.click()
            precondition(s.held == nil)
        }
        print(mode.title, "verified on", renderer.device.name)
    }
}

// Sample both settings at the same instant, with the same press positions.
func intensityComparison(_ renderer: Renderer) {
    let w = 1296
    let h = 638
    let labelWidth = 174
    let header = 52
    let row = 112
    let width = w + labelWidth
    let height = header + 2 * row
    let surface = renderer.target(w, h)
    let labels = renderer.art(width, height, 1) { a in
        a.box(CGRect(x: 0, y: 0, width: width, height: height), 0, 0x090813, 1)
        for i in 0...1 {
            let y = CGFloat(header + row / 2 + i * row)
            let check = CGRect(x: 18, y: y - 9, width: 18, height: 18)
            a.box(check, 4, i == 0 ? 0xB198EB : 0x191727, 1)
            a.box(check, 4, i == 0 ? 0xD4BEFF : 0x82749D, 1, stroke: 1)
            if i == 0 {
                a.line(22, y, 25.5, y + 3.5, 2.4, 0x120929)
                a.line(25, y + 4, 32, y - 4, 2.4, 0x120929)
            }
            a.text(i == 0 ? "50% calmer" : "Full energy", 47, y, 17, ivory, left: true)
        }
        a.line(18, CGFloat(header + row), 157, CGFloat(header + row), 1, lavender, 0.17)
    }
    let matte = bytes(labels)
    var s = PreviewState()
    s.size = [Float(w), Float(h)]
    s.half = true
    for frame in 0..<125 {
        autoreleasepool {
            if frame == 10 { s.together() }
            if frame == 70 { s.together(-1) }
            s.advance(1 / 25)
            var sheet = matte
            sheet.withUnsafeMutableBytes { dst in
                for i in 0...1 {
                    s.calm = i == 0
                    renderer.draw(surface, s)
                    let base = dst.baseAddress!.advanced(by: labelWidth * 4)
                    if i == 0 {
                        surface.getBytes(
                            base, bytesPerRow: width * 4, from: MTLRegionMake2D(0, 0, w, header), mipmapLevel: 0
                        )
                    }
                    surface.getBytes(
                        base.advanced(by: (header + i * row) * width * 4), bytesPerRow: width * 4,
                        from: MTLRegionMake2D(0, 179, w, row), mipmapLevel: 0)
                }
            }
            FileHandle.standardOutput.write(sheet)
        }
    }
}
