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

func icon(_ renderer: Renderer, _ path: String) throws {
    let tex = renderer.art(512, 512, 2) { a in
        let frame = CGRect(x: 41, y: 41, width: 430, height: 430)
        a.ctx.saveGState()
        a.ctx.setShadow(offset: CGSize(width: 0, height: -5), blur: 11, color: color(0x080619, 0.56).cgColor)
        a.box(frame, 96, 0x251351, 1)
        a.ctx.restoreGState()
        a.ctx.addPath(CGPath(roundedRect: frame, cornerWidth: 96, cornerHeight: 96, transform: nil))
        a.ctx.clip()
        a.galleryIcon()
        a.box(frame.insetBy(dx: 3, dy: 3), 93, 0xD6BBFF, 0.8, stroke: 3.5)
        a.circle(256, 256, 146, ivory, 0.48, stroke: 2.4)
        a.circle(256, 256, 156, ivory, 0.27, stroke: 1.5)
        a.emblem(256, 256, 154)
    }
    try png(tex, path)
}
extension Artwork {
    func galleryIcon() {
        gradient(0x140838, 0x702AC6, 39, 519)
        ctx.saveGState()
        ctx.translateBy(x: 256, y: 256)
        ctx.rotate(by: -0.6)
        for i in 0..<34 {
            let n = CGFloat(i)
            ctx.setFillColor(color(0xA265EA, 0.028).cgColor)
            ctx.fillEllipse(in: CGRect(x: -372, y: -138 + n * 5, width: 710, height: 300 - 8 * n))
        }
        ctx.restoreGState()
        for i in 0..<230 {
            let x = CGFloat((i * 109) % 439) + 34
            let y = CGFloat((i * i * 23 + i * 5) % 431) + 39
            if hypot(x - 256, y - 256) > 84 {
                circle(x, y, CGFloat(i % 5) * 0.49 + 0.39, ivory, CGFloat(i % 7) * 0.105 + 0.2)
            }
        }
        star(139, 105, 14, ivory, 0.86)
        star(397, 353, 22, ivory)
        star(355, 91, 9, ivory)
        star(101, 311, 9, ivory)
    }
}

func reel(_ renderer: Renderer, _ fps: Int, _ width: Int) {
    let surface = renderer.target(width, width * 10 / 16)
    var state = VisualState()
    state.time = 1.25
    func shot(_ seconds: Double) -> Int { Int((Double(fps) * seconds).rounded()) }
    // Start time, style and pointer in fractions of button height.
    let taps: [(Double, Int, Float, Float)] = [
        (0.72, 0, 1.03, -0.04), (1.96, 1, -1.09, 0.085), (3.22, 2, 1.28, -0.12),
        (6.75, 0, -1.24, 0.01), (8.26, 0, 0.96, -0.05),
        (10.7, 1, 1.1, 0.03), (12.52, 2, -1.02, 0.02),
    ]
    for frame in 0..<shot(19.5) {
        autoreleasepool {
            if frame == shot(6) {
                state.activate(.page(1))
                state.style = 0
            }
            if frame == shot(10) {
                state.activate(.page(2))
                state.style = 1
            }
            if frame == shot(12.2) {
                state.clearInteraction()
                state.style = 2
            }
            if frame == shot(14) {
                state.activate(.page(0))
                state.speed = 1
            }
            if frame == shot(4.54) || frame == shot(14.48) { state.activate(.ripple) }
            if frame == shot(16.86) { for i in state.visible { state.fire(i, -1.04, 0.03) } }
            for (when, i, x, y) in taps {
                let dt = frame - shot(when)
                let hold = shot(0.24)
                let b = state.box(i)
                if dt >= -shot(0.12) && dt <= hold + shot(0.14) {
                    let move = min(1, max(0, Float(dt) / Float(hold)))
                    let dx = x + 0.21 * move
                    state.pointer = CGPoint(x: CGFloat(b.x + dx * b.w), y: CGFloat(b.y + y * b.w))
                    if dt == 0 {
                        precondition(state.target() == .button(i))
                        state.activate(.button(i))
                    }
                    if dt == hold { state.held = nil }
                }
                if dt == hold + shot(0.14) + 1 { state.pointer = CGPoint(x: -800, y: -200) }
            }
            state.tick(1 / Float(fps))
            renderer.draw(surface, state)
            FileHandle.standardOutput.write(bytes(surface))
        }
    }
}
