import AppKit
import MetalKit

let colorSpace = CGColorSpace(name: CGColorSpace.sRGB)!
let bitmap = CGImageAlphaInfo.premultipliedFirst.rawValue | CGBitmapInfo.byteOrder32Little.rawValue

final class Renderer {
  let device: MTLDevice, queue: MTLCommandQueue
  let background: MTLRenderPipelineState, control: MTLRenderPipelineState,
    image: MTLRenderPipelineState, curtain: MTLRenderPipelineState, dusk: MTLRenderPipelineState
  let noise: MTLTexture
  var sheets = [Int: MTLTexture]()
  var recent: (MenuInk, MTLTexture)?
  var labels = [String: MTLTexture]()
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
    control = try pipeline("button", true)
    dusk = try pipeline("dusk", false)
    curtain = try pipeline("curtain", true)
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
  func art(_ w: Int = 1440, _ h: Int = 900, _ scale: Int = 2, _ paint: (Artwork) -> Void)
    -> MTLTexture
  {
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

  func backdrop(_ page: Int, _ command: MTLCommandBuffer) -> MTLTexture {
    if let t = sheets[page] { return t }
    let t = target(2880, 1800)
    var mode = Int32(page)
    let e = encoder(command, t)
    e.setRenderPipelineState(background)
    e.setFragmentTexture(noise, index: 0)
    e.setFragmentBytes(&mode, length: 4, index: 0)
    e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
    let drawing = art { a in
      if page == 0 { a.vista() } else { a.game(page) }
    }
    e.setRenderPipelineState(image)
    e.setFragmentTexture(drawing, index: 0)
    e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
    e.endEncoding()
    sheets[page] = t
    return t
  }
  func draw(_ dest: MTLTexture, _ state: Study, drawable: MTLDrawable? = nil) {
    let cmd = queue.makeCommandBuffer()!
    encode(dest, state, cmd)
    submit(cmd, drawable)
  }

  func encode(_ dest: MTLTexture, _ state: Study, _ cmd: MTLCommandBuffer) {
    let sky = backdrop(state.page.menu ? 0 : (state.page == .play ? 1 : 2), cmd)
    let e = encoder(cmd, dest)
    if state.page.menu {
      e.setRenderPipelineState(dusk)
      let elapsed: Float = state.clock - state.lastRejoin
      var params = Pt(state.clock, elapsed)
      e.setFragmentBytes(&params, length: MemoryLayout<Pt>.stride, index: 0)
      e.setFragmentTexture(noise, index: 1)
    } else {
      e.setRenderPipelineState(image)
    }
    e.setFragmentTexture(sky, index: 0)
    e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
    if state.page.menu {
      e.setRenderPipelineState(image)
      let key = state.ink
      if recent?.0 != key {
        recent = (key, art { a in a.lobby(key) })
      }
      e.setFragmentTexture(recent!.1, index: 0)
      e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
    }
    e.setRenderPipelineState(control)
    e.setFragmentTexture(noise, index: 0)
    let scale = Float(dest.width) / 1440
    for c in state.controls {
      if labels[c.caption] == nil {
        labels[c.caption] = art(672, 164, 2) { a in
          let descender = state.page != .play
          a.text(
            c.caption, 336, descender ? 75 : 82, state.page.menu ? 86 : 82, 0xFFF9F2,
            font: "Baskerville-SemiBold", tracking: 0.48, shadow: true)
        }
      }
      var f = state.frame(c, dest.width)
      let b = c.box
      let hx = b.z * 0.5 + b.w * 0.66
      let hy = b.w * 1.1
      let x = max(0, Int(scale * (b.x - hx)))
      let y = max(0, Int(scale * (b.y - hy)))
      e.setScissorRect(
        MTLScissorRect(
          x: x, y: y, width: min(dest.width, Int((b.x + hx) * scale + 1)) - x,
          height: min(dest.height, Int((b.y + hy) * scale + 1)) - y))
      e.setFragmentBytes(&f, length: MemoryLayout<Frame>.stride, index: 0)
      e.setFragmentTexture(labels[c.caption], index: 1)
      e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
    }
    var shade = state.shade
    if shade > 0 {
      e.setScissorRect(MTLScissorRect(x: 0, y: 0, width: dest.width, height: dest.height))
      e.setRenderPipelineState(curtain)
      e.setFragmentBytes(&shade, length: 4, index: 0)
      e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
    }
    e.endEncoding()
  }

  func submit(_ cmd: MTLCommandBuffer, _ drawable: MTLDrawable?) {
    if let d = drawable { cmd.present(d) }
    cmd.commit()
    if drawable == nil {
      cmd.waitUntilCompleted()
      if let error = cmd.error { fatalError(error.localizedDescription) }
    }
  }
}
