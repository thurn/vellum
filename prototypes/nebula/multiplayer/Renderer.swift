import AppKit
import MetalKit

let colorSpace = CGColorSpace(name: CGColorSpace.sRGB)!
let bitmap = CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue

final class Renderer {
    let device: MTLDevice, queue: MTLCommandQueue
    let background: MTLRenderPipelineState, control: MTLRenderPipelineState, image: MTLRenderPipelineState
    let noise: MTLTexture
    let scenic: MTLRenderPipelineState
    var sheets = [Int: MTLTexture]()
    var ink: MTLTexture?
    var headings: MTLTexture?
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
        background = try pipeline("scene", false)
        scenic = try pipeline("vista", false)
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
        pass.colorAttachments[0].loadAction = .clear
        pass.colorAttachments[0].clearColor = MTLClearColorMake(0.037, 0.031, 0.075, 1)
        pass.colorAttachments[0].storeAction = .store
        return cmd.makeRenderCommandEncoder(descriptor: pass)!
    }

    func reference(_ mode: Mode) -> MTLTexture {
        let name = mode == .desktop ? "Screen.png" : "Panel.png"
        let w = Int(mode.pixelSize.x)
        let h = Int(mode.pixelSize.y)
        guard let directory = ProcessInfo.processInfo.environment["NEBULA_REFERENCES"] else {
            return art(w, h, 1) { $0.referencePanel(mode) }
        }
        let url = URL(fileURLWithPath: directory).appendingPathComponent(name)
        guard let src = CGImageSourceCreateWithURL(url as CFURL, nil),
              let frame = CGImageSourceCreateImageAtIndex(src, 0, nil),
              frame.width == w, frame.height == h else {
            fatalError("Expected a \(w) by \(h) PNG at \(url.path)")
        }
        let out = target(w, h)
        let ctx = CGContext(
            data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: w * 4,
            space: colorSpace, bitmapInfo: bitmap)!
        ctx.draw(frame, in: CGRect(x: 0, y: 0, width: w, height: h))
        out.replace(
            region: MTLRegionMake2D(0, 0, w, h), mipmapLevel: 0, withBytes: ctx.data!, bytesPerRow: w * 4)
        return out
    }
    func backdrop(_ mode: Mode, _ cmd: MTLCommandBuffer) -> MTLTexture {
        let key = Int(mode.treatment)
        if let t = sheets[key] { return t }
        let t: MTLTexture
        if mode == .custom {
            t = target(2880, 1800)
            let e = encoder(cmd, t)
            e.setRenderPipelineState(scenic)
            e.setFragmentTexture(noise, index: 0)
            e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
            let panel = art { $0.lobby() }
            e.setRenderPipelineState(image)
            e.setFragmentTexture(panel, index: 0)
            e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
            e.endEncoding()
        } else {
            t = reference(mode)
        }
        precondition(t.width == Int(mode.pixelSize.x) && t.height == Int(mode.pixelSize.y))
        sheets[key] = t
        return t
    }
    func draw(_ dest: MTLTexture, _ input: PreviewState, drawable: MTLDrawable? = nil) {
        var state = input
        state.size = Point(Float(dest.width), Float(dest.height))
        let cmd = queue.makeCommandBuffer()!
        let frame = backdrop(state.mode, cmd)
        if ink == nil {
            ink = art(672, 164, 2) { a in
                a.text(
                    "Host game", 336, 75, 84, 0xFFF9F2, font: "Baskerville-SemiBold", tracking: 0.65,
                    shadow: true)
            }
        }
        let e = encoder(cmd, dest)
        if state.mode == .compare {
            if headings == nil {
                headings = art(1944, 78, 2) { a in
                    for i in 0..<3 {
                        let x = 324 + CGFloat(i) * 648
                        let offset: CGFloat = i == 0 ? 40 : 57
                        a.symbol(x - offset, 39, i, 0.49)
                        a.text(variants[i], x + 26, 38, 32, ivory, font: titleFont, tracking: 0.35)
                    }
                }
            }
            let place = state.places[0]
            let h = place.size.y * state.mode.titleHeight / state.mode.pixelSize.y
            e.setViewport(
                MTLViewport(
                    originX: Double(place.origin.x), originY: Double(max(0, place.origin.y - h)),
                    width: Double(place.size.x * 3), height: Double(h), znear: 0, zfar: 1))
            e.setRenderPipelineState(image)
            e.setFragmentTexture(headings, index: 0)
            e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        }
        for place in state.places {
            let pos = place.origin
            let s = place.size
            e.setViewport(
                MTLViewport(
                    originX: Double(max(0, pos.x)), originY: Double(max(0, pos.y)), width: Double(s.x),
                    height: Double(s.y), znear: 0, zfar: 1))
            var uniforms = state.uniforms(place)
            e.setFragmentBytes(&uniforms, length: MemoryLayout<Uniforms>.stride, index: 0)
            e.setScissorRect(MTLScissorRect(x: 0, y: 0, width: dest.width, height: dest.height))
            e.setRenderPipelineState(background)
            e.setFragmentTexture(frame, index: 0)
            e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
            if state.original { continue }
            let b = uniforms.box
            let mid = place.world(Point(b.x, b.y), state.mode)
            let extent = Point(b.z * 0.5 + b.w * 0.71, b.w * 1.14) * s / state.mode.pixelSize
            let x = max(0, Int(mid.x - extent.x))
            let y = max(0, Int(mid.y - extent.y))
            e.setScissorRect(
                MTLScissorRect(
                    x: x, y: y, width: min(dest.width, Int(mid.x + extent.x + 1)) - x,
                    height: min(dest.height, Int(mid.y + extent.y + 1)) - y))
            e.setRenderPipelineState(control)
            e.setFragmentTexture(noise, index: 0)
            e.setFragmentTexture(ink, index: 1)
            e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
        }
        e.endEncoding()
        if let d = drawable { cmd.present(d) }
        cmd.commit()
        if drawable == nil {
            cmd.waitUntilCompleted()
            if let error = cmd.error { fatalError(error.localizedDescription) }
        }
    }
}
