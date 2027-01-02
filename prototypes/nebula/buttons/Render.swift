import AppKit
import MetalKit

typealias Vec = SIMD4<Float>
struct Frame {
    var box = Vec.zero
    var view = Vec.zero
    var finish = Vec.zero
    var cursor = Vec.zero
    var event = (Vec.zero, Vec.zero, Vec.zero, Vec.zero)
}
struct VisualState {
    var mode = 0, style = 0, speed = 0
    var frozen = false
    var calm = true
    func radius(_ i: Int) -> Float { calm || i == 0 ? 0.2 : 0 }
    var time: Float = 0
    var pointer = CGPoint(x: -800, y: -200)
    var held: Int?
    var hover: [Float] = [0, 0, 0]
    var hold: [Float] = [0, 0, 0]
    var waves = Array(repeating: [Vec](), count: 3)
    var visible: [Int] { mode == 0 ? [0, 1, 2] : [style] }
    func box(_ index: Int) -> Vec {
        switch mode {
        case 1: return Vec(1161, 780, 398, 91)
        case 2: return Vec(1250, 730, 265, 61)
        default: return Vec(929, Float(centerY[index]), 563, 126)
        }
    }
    func local(_ i: Int) -> SIMD2<Float> {
        let b = box(i)
        return (SIMD2(Float(pointer.x), Float(pointer.y)) - SIMD2(b.x, b.y)) / b.w
    }
    func hit() -> Int? {
        for i in visible {
            let p = local(i)
            let b = box(i)
            let x = abs(p.x) - b.z / b.w * 0.5
            let y = abs(p.y) - 0.5
            if max(x, y) > 0 { continue }
            let r = radius(i)
            if r > 0 {
                if hypot(max(0, x + r), max(0, y + r)) <= r { return i }
                continue
            }
            if i == 1 && x + y > -0.19 { continue }
            if i == 2 && x + 0.7 * y > -0.32 { continue }
            return i
        }
        return nil
    }
    mutating func fire(_ i: Int, _ x: Float = 0, _ y: Float = 0, _ at: Float? = nil) {
        waves[i].append(Vec(x, y, at ?? time, 0))
        if waves[i].count > 4 { waves[i].removeFirst() }
    }
    mutating func tick(_ dt: Float) {
        if !frozen { time += dt * [1, 0.5, 0.25][speed] }
        let hot = hit()
        for i in 0..<3 {
            hover[i] += ((hot == i ? 1 : 0) - hover[i]) * (1 - exp(-dt * 10))
            hold[i] += ((held == i ? 1 : 0) - hold[i]) * (1 - exp(-dt * 23))
        }
    }
    func uniform(_ i: Int, _ width: Int) -> Frame {
        var e = Array(repeating: Vec(0, 0, 10, 0), count: 4)
        var dip: Float = 0
        for (j, impulse) in waves[i].enumerated() {
            let age = time - impulse.z
            e[j] = Vec(impulse.x, impulse.y, age, 0)
            if age > 0 && age < 0.5 { dip += 0.029 * sin(age * 19) * exp(-age * 8.3) }
        }
        let h = hover[i]
        let down = hold[i]
        let p = local(i)
        let energy: Float = calm ? 0.5 : 1
        let scale = 1 + energy * (0.016 * h - 0.026 * down - min(dip, 0.026))
        return Frame(
            box: box(i), view: Vec(time, Float(i), h, down),
            finish: Vec(energy, radius(i), 0, 0),
            cursor: Vec(p.x, p.y, scale, 1440 / Float(width)), event: (e[0], e[1], e[2], e[3]))
    }
}

let colorSpace = CGColorSpace(name: CGColorSpace.sRGB)!
let bitmap = CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue

final class Renderer {
    let device: MTLDevice, queue: MTLCommandQueue
    let background: MTLRenderPipelineState, control: MTLRenderPipelineState, image: MTLRenderPipelineState
    let noise: MTLTexture
    var backdrops = [Int: MTLTexture](), overlays = [Int: MTLTexture](), labels = [Int: MTLTexture]()
    var heading: MTLTexture?
    var headerIndex = -1
    init() throws {
        let dev = MTLCreateSystemDefaultDevice()!
        device = dev
        queue = dev.makeCommandQueue()!
        let source =
            Bundle.main.url(forResource: "Nebula", withExtension: "metal")
            ?? URL(fileURLWithPath: "Nebula.metal")
        let lib = try dev.makeLibrary(source: String(contentsOf: source, encoding: .utf8), options: nil)
        func pipeline(_ entry: String, _ blend: Bool) throws -> MTLRenderPipelineState {
            let d = MTLRenderPipelineDescriptor()
            d.vertexFunction = lib.makeFunction(name: "screen")
            d.fragmentFunction = lib.makeFunction(name: entry)
            let c = d.colorAttachments[0]!
            c.pixelFormat = .bgra8Unorm
            c.isBlendingEnabled = blend
            c.sourceRGBBlendFactor = .one
            c.sourceAlphaBlendFactor = .one
            c.destinationRGBBlendFactor = .oneMinusSourceAlpha
            c.destinationAlphaBlendFactor = .oneMinusSourceAlpha
            return try dev.makeRenderPipelineState(descriptor: d)
        }
        background = try pipeline("backdrop", false)
        control = try pipeline("button", true)
        image = try pipeline("sprite", true)
        let desc = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .r8Unorm, width: 512, height: 512, mipmapped: false)
        desc.storageMode = .shared
        noise = dev.makeTexture(descriptor: desc)!
        var seed: UInt32 = 1489
        let samples = (0..<(512 * 512)).map { _ -> UInt8 in
            seed = 1_664_525 &* seed &+ 1_013_904_223
            return UInt8(seed >> 24)
        }
        noise.replace(
            region: MTLRegionMake2D(0, 0, 512, 512), mipmapLevel: 0, withBytes: samples, bytesPerRow: 512)
    }

    func target(_ w: Int, _ h: Int) -> MTLTexture {
        let d = MTLTextureDescriptor.texture2DDescriptor(
            pixelFormat: .bgra8Unorm, width: w, height: h, mipmapped: false)
        d.storageMode = .shared
        d.usage = [.renderTarget, .shaderRead]
        return device.makeTexture(descriptor: d)!
    }
    func art(_ w: Int = 1440, _ h: Int = 900, _ scale: Int = 2, _ paint: (Artwork) -> Void) -> MTLTexture {
        let width = w * scale
        let height = h * scale
        let t = target(width, height)
        let ctx = CGContext(
            data: nil, width: width, height: height, bitsPerComponent: 8, bytesPerRow: width * 4,
            space: colorSpace, bitmapInfo: bitmap)!
        ctx.translateBy(x: 0, y: CGFloat(height))
        ctx.scaleBy(x: CGFloat(scale), y: -CGFloat(scale))
        NSGraphicsContext.saveGraphicsState()
        NSGraphicsContext.current = NSGraphicsContext(cgContext: ctx, flipped: true)
        paint(Artwork(ctx: ctx))
        NSGraphicsContext.restoreGraphicsState()
        t.replace(
            region: MTLRegionMake2D(0, 0, width, height), mipmapLevel: 0, withBytes: ctx.data!,
            bytesPerRow: width * 4)
        return t
    }
    func encoder(_ cmd: MTLCommandBuffer, _ dest: MTLTexture) -> MTLRenderCommandEncoder {
        let pass = MTLRenderPassDescriptor()
        pass.colorAttachments[0].texture = dest
        pass.colorAttachments[0].loadAction = .dontCare
        pass.colorAttachments[0].storeAction = .store
        return cmd.makeRenderCommandEncoder(descriptor: pass)!
    }
    func draw(_ dest: MTLTexture, _ state: VisualState, drawable: MTLDrawable? = nil) {
        let cmd = queue.makeCommandBuffer()!
        let mode = state.mode
        if backdrops[mode] == nil {
            let t = target(2880, 1800)
            let enc = encoder(cmd, t)
            enc.setRenderPipelineState(background)
            enc.setFragmentTexture(noise, index: 0)
            var u = Frame()
            u.view.y = Float(mode)
            enc.setFragmentBytes(&u, length: MemoryLayout<Frame>.stride, index: 0)
            enc.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
            enc.endEncoding()
            backdrops[mode] = t
        }
        if labels[mode] == nil {
            labels[mode] = art(490, 164, 2) { a in
                let label = mode == 2 ? "My Turn" : "Play"
                let size: CGFloat = mode == 2 ? 73 : 86
                a.text(
                    label, 245, 76, size, 0xFFF9F2, font: "Baskerville-SemiBold", tracking: 0.8, shadow: true)
            }
        }
        let key = mode == 0 ? 0 : 3 * mode + state.style
        if overlays[key] == nil {
            overlays[key] = art { a in
                switch mode {
                case 1: a.menu(state.style)
                case 2: a.table(state.style)
                default: a.gallery()
                }
            }
        }
        let k = mode * 10 + state.speed + (state.frozen ? 4 : 0) + (state.calm ? 100 : 0)
        if headerIndex != k {
            heading = art(1440, 112) { $0.header(mode, state.frozen, state.speed, state.calm) }
            headerIndex = k
        }
        let e = encoder(cmd, dest)
        func sprite(_ t: MTLTexture, _ h: Double = 900) {
            e.setViewport(
                MTLViewport(
                    originX: 0, originY: 0, width: Double(dest.width),
                    height: Double(dest.height) * h / 900, znear: 0, zfar: 1))
            e.setRenderPipelineState(image)
            e.setFragmentTexture(t, index: 0)
            e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        }
        sprite(backdrops[mode]!)
        sprite(overlays[key]!)
        sprite(heading!, 112)
        e.setViewport(
            MTLViewport(
                originX: 0, originY: 0, width: Double(dest.width), height: Double(dest.height), znear: 0,
                zfar: 1))
        e.setRenderPipelineState(control)
        e.setFragmentTexture(noise, index: 0)
        e.setFragmentTexture(labels[mode], index: 1)
        let f = Float(dest.width) / 1440
        for i in state.visible {
            var u = state.uniform(i, dest.width)
            let b = u.box
            let w = b.z * 0.5 + b.w * 0.63
            let h = b.w * 1.12
            let x = max(0, Int((b.x - w) * f))
            let y = max(0, Int((b.y - h) * f))
            e.setScissorRect(
                MTLScissorRect(
                    x: x, y: y, width: min(dest.width, Int((b.x + w) * f)) - x,
                    height: min(dest.height, Int((b.y + h) * f)) - y))
            e.setFragmentBytes(&u, length: MemoryLayout<Frame>.stride, index: 0)
            e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        }
        e.endEncoding()
        if let present = drawable { cmd.present(present) }
        cmd.commit()
        if drawable == nil {
            cmd.waitUntilCompleted()
            if let error = cmd.error { fatalError(error.localizedDescription) }
        }
    }
}
