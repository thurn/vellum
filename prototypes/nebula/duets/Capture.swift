import AppKit
import MetalKit

// Offscreen exports use the interactive renderer and its normal press handler.
let args = CommandLine.arguments

func bytes(_ t: MTLTexture, stripOnly: Bool = false) -> Data {
  let h = stripOnly ? t.height * 2 / 5 : t.height
  var d = Data(count: t.width * h * 4)
  d.withUnsafeMutableBytes { data in
    t.getBytes(
      data.baseAddress!, bytesPerRow: t.width * 4,
      from: MTLRegionMake2D(0, (t.height - h) / 2, t.width, h),
      mipmapLevel: 0)
  }
  return d
}
func png(_ t: MTLTexture, _ path: String, stripOnly: Bool = false) throws {
  let im = CGImage(
    width: t.width, height: stripOnly ? t.height * 2 / 5 : t.height, bitsPerComponent: 8,
    bitsPerPixel: 32, bytesPerRow: t.width * 4,
    space: colorSpace, bitmapInfo: CGBitmapInfo(rawValue: bitmap),
    provider: CGDataProvider(data: bytes(t, stripOnly: stripOnly) as CFData)!,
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
  // Holding time fixed isolates the palette change from the sky's drift.
  for page in 1..<pages.count {
    var faces = [Data]()
    var primaries = [Data]()
    for palette in names.indices {
      var s = PairState()
      s.show(page, palette)
      let still = pixels(s)
      faces.append(core(still, s.controls[0]))
      primaries.append(core(still, s.controls[1]))
    }
    precondition(Set(faces).count == names.count && Set(primaries).count == 1)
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
          core(before, c) != core(after, c), "Check idle motion for " + c.caption)
        var gesture = s
        gesture.pointer = c.center + Pt(c.box.w, 0)
        gesture.click()
        precondition(gesture.down == c.index)
        gesture.tick(0.14)
        var control = s
        control.pointer = gesture.pointer
        control.tick(0.14)
        precondition(core(pixels(gesture), c) != core(pixels(control), c))
        precondition(core(pixels(gesture), mate) == core(pixels(control), mate))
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
      let rim = pixels(s)
      s.calm = true
      let calm = pixels(s)
      precondition(rim != after)
      for c in s.controls {
        precondition(core(calm, c) != core(rim, c))
      }
    }
    print(pages[page], "passed")
  }
}
func proofs(_ r: Renderer, _ directory: String) throws {
  let target = r.target(2880, 1800)
  func save(
    _ name: String, _ page: Int, _ palette: Int = 0, original: Bool = true, calm: Bool = false
  ) throws {
    var s = PairState()
    s.show(page, palette)
    s.original = original
    s.calm = calm
    r.draw(target, s)
    try png(target, directory + "/" + name + ".png", stripOnly: page == strip)
  }
  try save("Duets", 0)
  try save("Stacks", strip)
  try save("SimpleRim", 0, original: false)
  try save("Calmer", 0, calm: true)
  for (i, file) in ["Opal", "Aurora", "RoseGold"].enumerated() {
    try save(file, 1, i)
  }
  try save("OpeningHand", 2, 1)
  try save("SideBySide", 3, 2)
}

func reel(_ r: Renderer, _ close: Bool) {
  let fps = 60
  let target = r.target(1920, 1200)
  var state = PairState()
  if close { state.show(strip, 0) }
  for f in 0..<(fps * (close ? 6 : 19)) {
    autoreleasepool {
      if close {
        if f == 65 { state.replay(true) }
        if f == 212 { state.replay(false) }
      } else {
        if f == 35 { state.replay(true) }
        if f == 135 { state.replay(false) }
        if f == 4 * fps { state.show(1, 0) }
        if f == 8 * fps { state.show(2, 1) }
        if f == 12 * fps { state.show(3, 2) }
        if f == 16 * fps {
          state.show(0, 0)
          state.original = false
        }
        if f == 17 * fps { state.replay(true) }
        if f >= 4 * fps && f < 16 * fps {
          let within = (f - 4 * fps) % (4 * fps)
          let secondary = within < 120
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
      state.tick(1 / Float(fps))
      r.draw(target, state)
      FileHandle.standardOutput.write(bytes(target, stripOnly: close))
    }
  }
}
