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

func check(_ r: Renderer) {
    let target = r.target(1440, 900)
    func pixels(_ s: PairState) -> Data {
        r.draw(target, s)
        return bytes(target)
    }
    func core(_ image: Data, _ c: Control) -> Data {
        var p = Data()
        for y in Int(c.box.y - 21)..<Int(c.box.y + 21) {
            let base = (y * 1440 + Int(c.box.x)) * 4
            p.append(image[(base - 400)..<(base + 400)])
        }
        return p
    }
    for page in pages.indices {
        for layout in 0..<(page == 0 ? 1 : 3) {
            var s = PairState()
            s.show(page, layout)
            let before = pixels(s)
            s.tick(0.48)
            let after = pixels(s)
            for c in s.controls {
                precondition(c.contains(c.center))
                let corner = c.center + Pt(c.box.z * 0.5 - 1, c.box.w * 0.5 - 1)
                precondition(s.controls.filter { $0.contains(corner) }.count == 1)
                let mate = s.controls.first(where: { $0.index == (c.index ^ 1) })!
                let gap = (mate.center + c.center) / 2
                precondition(!s.controls.contains(where: { $0.contains(gap) }))
                precondition(
                    c.secondary == (core(before, c) == core(after, c)), "Check idle motion for " + c.caption)
                var gesture = s
                gesture.pointer = c.center + Pt(c.box.w, 0)
                gesture.click()
                precondition(gesture.down == c.index)
                gesture.tick(0.14)
                precondition(core(pixels(gesture), c) != core(after, c))
                gesture.down = nil
                gesture.pointer = [-500, -500]
                gesture.tick(3)
                let settled = pixels(gesture)
                gesture.wave[c.index] = []
                precondition(pixels(gesture) == settled)
            }
            s.paused = true
            s.tick(1)
            precondition(pixels(s) == after)
            s.original = false
            precondition(pixels(s) != after)
            s.calm = true
            precondition(pixels(s) != after)
        }
        print(pages[page], "passed")
    }
}
func reel(_ r: Renderer, _ gif: Bool) {
    let fps = gif ? 25 : 60
    let target = r.target(gif ? 1152 : 1920, gif ? 720 : 1200)
    var state = PairState()
    for f in 0..<(fps * (gif ? 5 : 19)) {
        autoreleasepool {
            let t = Double(f) / Double(fps)
            if gif {
                if f == 13 { state.replay(false) }
                if f == 68 { state.replay(true) }
            } else {
                if f == 35 { state.replay(false) }
                if f == 130 { state.replay(true) }
                if f == 4 * fps { state.show(1, 0) }
                if f == 8 * fps { state.show(2, 0) }
                if f == 12 * fps { state.show(3, 0) }
                if f == 16 * fps {
                    state.show(0, 2)
                    state.original = false
                }
                if f == 17 * fps { state.replay(false) }
                if t >= 4 && t < 16 {
                    let within = (f - 4 * fps) % (4 * fps)
                    let secondary = within >= 120
                    let phase = within % 120
                    let c = state.controls[secondary ? 0 : 1]
                    if phase >= 23 && phase <= 55 {
                        state.pointer = c.center + Pt((secondary ? -1.04 : 1.06) * c.box.w, 0)
                        if phase == 34 { state.click() }
                        if phase == 46 { state.down = nil }
                    } else {
                        state.pointer = [-500, -500]
                    }
                }
            }
            state.tick((gif ? 0.59 : 1) / Float(fps))
            r.draw(target, state)
            FileHandle.standardOutput.write(bytes(target))
        }
    }
}
