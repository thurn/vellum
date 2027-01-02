import AppKit
import Metal

private let galleryText = 0xEDEAF8
private let galleryFaint = 0xB1A9C9
private let galleryLight = 0xC7ADFF

extension Artwork {
  func gallery(_ model: GalleryLayout) {
    ctx.setLineCap(.round)
    box(GalleryLayout.canvas, 0, 0x100F19, 1)
    wash(405, 40, 801, 306, 0x6849A0, 0.11)
    box(CGRect(x: 0, y: 0, width: 292, height: 900), 0, 0x191623, 1)
    line(292, 0, 292, 900, 1, 0x39334F)
    wash(59, 45, 234, 140, 0x7858B2, 0.13)
    emblem(49, 56, 22)
    text("Nebula", 89, 56, 38, ivory, font: titleFont, tracking: 0.48, left: true)
    line(26, 99, 266, 99, 0.9, lavender, 0.26)
    text("SCREENS", 27, 126, 14, galleryFaint, tracking: 2.55, left: true)
    if GalleryScreen.all.count > GalleryLayout.rows {
      for (step, rect) in GalleryLayout.paging {
        let x = rect.midX
        let y = rect.midY
        let alpha: CGFloat = model.canBrowse(step) ? 1 : 0.28
        if model.hover == .browse(step) { circle(x, y, 16, 0x564775) }
        for s: CGFloat in [-1, 1] {
          line(x - 3 * CGFloat(step), y + 6 * s, x + 3 * CGFloat(step), y, 1.8, ivory, alpha)
        }
      }
    }
    for i in model.visible {
      let rect = GalleryLayout.thumbnail(i)
      let item = GalleryScreen.all[i]
      let active = model.index == i
      let hot = model.hover == .screen(i)
      if active || hot {
        let tile = CGRect(x: 14, y: rect.minY - 12, width: 264, height: 211)
        box(tile, 10, active ? 0x352B50 : 0x262135, 1)
        if active { box(tile, 10, 0x9075CD, 0.83, stroke: 1.3) }
      }
      box(rect.insetBy(dx: -0.75, dy: -0.75), 1, 0x7C6F97, active ? 1 : 0.45, stroke: 1.3)
      let y = rect.maxY + 24
      text(
        item.title, rect.minX, y, 18, active ? 0xF9F7FF : galleryText, font: "AvenirNext-DemiBold",
        left: true)
      if item.states.count > 1 {
        text("\(item.states.count) states", rect.maxX - 31, y, 15, galleryLight)
      }
    }
    let frame = GalleryLayout.preview
    text(model.current.title, frame.minX, 58, 41, ivory, font: titleFont, left: true)
    for (action, rect) in GalleryLayout.tools {
      let hot = model.hover == action
      let x = rect.minX + 24
      let y = rect.midY
      let stroke = hot ? ivory : galleryLight
      box(rect, 8, hot ? 0x403354 : 0x211E30, 1)
      box(rect, 8, hot ? galleryLight : 0x4B435E, 0.85, stroke: 1)
      let label: String
      switch action {
      case .ripple:
        label = "Ripple"
        for r: CGFloat in [2.5, 6, 10] {
          circle(x, y, r, stroke, r == 10 ? 0.68 : 1, stroke: r == 2.5 ? 0 : 1.25)
        }
      case .pause:
        label = model.paused ? "Resume" : "Pause"
        if model.paused {
          ctx.setFillColor(color(stroke).cgColor)
          ctx.addLines(between: [
            CGPoint(x: x - 5, y: y - 8), CGPoint(x: x + 8, y: y), CGPoint(x: x - 5, y: y + 8),
          ])
          ctx.fillPath()
        } else {
          for d: CGFloat in [-3.6, 3.6] { line(x + d, y - 6, x + d, y + 6, 3, stroke) }
        }
      case .expand:
        label = "Expand"
        for dx: CGFloat in [-1, 1] {
          for dy: CGFloat in [-1, 1] {
            line(x + dx * 8, y + dy * 8, x + dx * 3, y + dy * 8, 1.72, stroke)
            line(x + dx * 8, y + dy * 8, x + dx * 8, y + dy * 3, 1.72, stroke)
          }
        }
      default: continue
      }
      text(label, x + 21, y, 17.5, hot ? ivory : galleryText, left: true)
    }
    box(frame.insetBy(dx: -1, dy: -1), 1, 0x534C66, 0.9, stroke: 1.55)
    text("STATE", frame.minX, 845, 14, galleryFaint, tracking: 2.4, left: true)
    if model.current.states.count == 1 {
      text(model.selected.rawValue, 424, 845, 19, galleryText, left: true)
    } else {
      for (state, rect) in model.tabs {
        let picked = model.selected == state
        let hot = model.hover == .preset(state)
        if picked || hot { box(rect, 8, picked ? 0x392C56 : 0x231E35, 1) }
        if picked { box(rect, 8, 0x9175C7, 0.9, stroke: 1) }
        text(state.rawValue, rect.midX, rect.midY, 18, picked || hot ? 0xFDFBFF : galleryFaint)
      }
    }
  }
}

// Inactive screens are rendered once. The large preview and selected
// thumbnail share one live texture and a single simulation clock.
final class GalleryView {
  let renderer: Renderer
  private var shell: (GalleryLayout, MTLTexture)?
  private var thumbnails = [Preset: MTLTexture]()
  private var active: MTLTexture?
  init(_ renderer: Renderer) { self.renderer = renderer }

  func draw(_ destination: MTLTexture, _ gallery: Gallery, drawable: MTLDrawable? = nil) {
    if gallery.expanded {
      renderer.draw(destination, gallery.state, drawable: drawable)
      return
    }
    let layout = gallery.layout
    let preview = GalleryLayout.preview
    if shell?.0 != layout { shell = (layout, renderer.art { $0.gallery(layout) }) }
    let cmd = renderer.queue.makeCommandBuffer()!
    let scale = CGFloat(destination.width) / 1440
    let unit = max(1, Int((preview.width * scale / 8).rounded()))
    if active?.width != 8 * unit { active = renderer.target(8 * unit, 5 * unit) }
    let live = active!
    for i in layout.visible where i != layout.index {
      let preset = GalleryScreen.all[i].states[0]
      if thumbnails[preset] == nil {
        var study = Study()
        preset.load(into: &study)
        let thumbnail = renderer.target(480, 300)
        renderer.encode(thumbnail, study, cmd)
        thumbnails[preset] = thumbnail
      }
    }
    renderer.encode(live, gallery.state, cmd)
    let e = renderer.encoder(cmd, destination)
    e.setRenderPipelineState(renderer.image)
    func blit(_ texture: MTLTexture, _ rect: CGRect) {
      e.setViewport(
        MTLViewport(
          originX: Double(rect.minX * scale), originY: Double(rect.minY * scale),
          width: Double(rect.width * scale), height: Double(rect.height * scale),
          znear: 0, zfar: 1))
      e.setFragmentTexture(texture, index: 0)
      e.drawPrimitives(type: .triangle, vertexStart: 0, vertexCount: 3)
    }
    blit(shell!.1, GalleryLayout.canvas)
    for i in layout.visible {
      let preset = GalleryScreen.all[i].states[0]
      blit(i == layout.index ? live : thumbnails[preset]!, GalleryLayout.thumbnail(i))
    }
    blit(live, preview)
    e.endEncoding()
    renderer.submit(cmd, drawable)
  }
}
