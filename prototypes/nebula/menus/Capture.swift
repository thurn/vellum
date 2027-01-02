import AppKit
import MetalKit

// Offscreen exports use the interactive renderer and its normal press handler.
let args = CommandLine.arguments

func bytes(_ t: MTLTexture) -> Data {
  let h = t.height
  var d = Data(count: t.width * h * 4)
  d.withUnsafeMutableBytes { data in
    t.getBytes(
      data.baseAddress!, bytesPerRow: t.width * 4,
      from: MTLRegionMake2D(0, (t.height - h) / 2, t.width, h),
      mipmapLevel: 0)
  }
  return d
}
func png(_ t: MTLTexture, _ path: String) throws {
  let im = CGImage(
    width: t.width, height: t.height, bitsPerComponent: 8,
    bitsPerPixel: 32, bytesPerRow: t.width * 4,
    space: colorSpace, bitmapInfo: CGBitmapInfo(rawValue: bitmap),
    provider: CGDataProvider(data: bytes(t) as CFData)!,
    decode: nil, shouldInterpolate: true, intent: .defaultIntent)!
  let image = NSBitmapImageRep(cgImage: im)
  try image.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path))
}

func proofs(_ r: Renderer, _ folder: String) throws {
  let target = r.target(2880, 1800)
  var s = Study()
  func save(_ name: String) throws {
    r.draw(target, s)
    try png(target, folder + "/" + name + ".png")
  }
  try save("Direct")
  s.pointer = [1070, 479]
  s.click()
  s.setText("VIOLET-7K2")
  s.tick(0.55)
  try save("Invite")
  s.pointer = [-500, -500]
  s.show(.selector)
  try save("Selector")
  s.pointer = [1060, 423]
  s.click()
  try save("Code")
  s.pointer = [1060, 539]
  s.click()
  try save("Return")
  s = Study()
  s.show(.play)
  try save("InPlay")
  s.show(.hand)
  try save("OpeningHand")
  let view = GalleryView(r)
  var gallery = Gallery()
  view.draw(target, gallery)
  try png(target, folder + "/Gallery.png")
  gallery.load(.join)
  view.draw(target, gallery)
  try png(target, folder + "/GalleryInvite.png")
  gallery.load(.play)
  view.draw(target, gallery)
  try png(target, folder + "/GalleryPlay.png")
}

func check(_ r: Renderer) {
  let target = r.target(1440, 900)
  func pixels(_ s: Study) -> Data {
    r.draw(target, s)
    return bytes(target)
  }
  func face(_ d: Data, _ c: Control) -> Data {
    var data = Data()
    for y in Int(c.box.y - 19)..<Int(c.box.y + 19) {
      let base = 4 * (1440 * y + Int(c.box.x))
      data.append(d[(base - 402)..<(base + 402)])
    }
    return data
  }
  var direct = Study()
  let empty = pixels(direct)
  direct.tick(0.52)
  let drift = pixels(direct)
  for c in direct.controls {
    let moving = face(empty, c) != face(drift, c)
    precondition(moving == (c.index == 0))
  }
  direct.pointer = [mid, 561]
  direct.click()
  precondition(direct.down == nil && direct.departure == nil)
  direct.pointer = [mid, 479]
  direct.click()
  direct.setText(" ")
  direct.enter()
  precondition(direct.focused && direct.departure == nil)
  direct.setText("MOON")
  direct.tick(1)
  precondition(direct.balance > 0.99 && direct.active == 1)
  direct.enter()
  precondition(direct.departure != nil && direct.wave[1].count == 1)
  direct.tick(0.78)
  precondition(direct.shade > 0.99)
  direct.tick(0.5)
  precondition(direct.page == .play && direct.shade == 0)
  direct.escape()
  precondition(direct.page == .direct && direct.invite == "MOON")
  direct.setText("")
  direct.tick(1)
  precondition(direct.balance < 0.01 && direct.active == 0)
  direct.pointer = [mid, 742]
  direct.click()
  direct.tick(1)
  precondition(direct.page == .play)
  direct.escape()
  direct.pointer = [1383, 54]
  direct.click()
  precondition(direct.controls.isEmpty)
  direct.pointer = [mid, 450]
  direct.click()
  precondition(direct.visible)
  print("Direct invites, menu navigation and preview passed")
  for route in Route.allCases {
    var s = Study()
    s.show(.selector)
    s.pointer = [mid, route.y]
    s.click()
    precondition(s.selected == route && s.controls[0].caption == route.title)
    if route == .join {
      precondition(!s.available && s.focused)
      s.enter()
      precondition(s.departure == nil)
      s.setText("STAR")
    }
    s.enter()
    s.tick(1.3)
    precondition(s.page == .play)
    s.escape()
    precondition(s.page == .selector && s.selected == route)
  }
  print("Selector paths passed")
  checkGallery(r)
  for page in Page.allCases {
    var s = Study()
    s.show(page)
    if page == .direct {
      s.setText("STAR")
      s.tick(1)
    }
    let still = pixels(s)
    s.paused = true
    s.tick(1)
    precondition(still == pixels(s))
    s.paused = false
    for c in s.controls {
      var gesture = s
      gesture.pointer = c.center + Pt(c.box.w * 1.12, 0)
      gesture.click()
      precondition(gesture.down == c.index)
      gesture.down = nil
      gesture.tick(0.12)
      var compare = gesture
      compare.wave[c.index] = []
      let ripple = pixels(gesture)
      let plain = pixels(compare)
      precondition(face(ripple, c) != face(plain, c))
      for other in s.controls where other.index != c.index {
        precondition(face(ripple, other) == face(plain, other))
      }
      gesture.tick(3)
      compare.tick(3)
      let destination: Page = page.menu ? .play : page
      precondition(gesture.page == destination && pixels(gesture) == pixels(compare))
    }
    // Ripple previews the active button without taking the menu action.
    var preview = s
    preview.replay()
    preview.tick(0.12)
    var idle = s
    idle.tick(0.12)
    let active = s.controls[s.active]
    precondition(face(pixels(preview), active) != face(pixels(idle), active))
    preview.tick(3)
    idle.tick(3)
    precondition(preview.page == page && pixels(preview) == pixels(idle))
    print(page.title, "passed")
  }
}

func reel(_ r: Renderer) {
  let image = r.target(1920, 1200)
  var state = Study()
  let sample = "VIOLET-7K2"
  for frame in 0..<1140 {
    autoreleasepool {
      switch frame {
      case 70: state.pointer = [1054, 286]
      case 107, 221, 304, 420, 750, 849, 943: state.click()
      case 116, 230, 317, 429, 756, 856, 952: state.down = nil
      case 174, 247, 340, 564, 646, 713, 793, 890, 1015: state.pointer = [-500, -500]
      case 203: state.pointer = [1213, 733]
      case 284: state.pointer = [1324, 786]
      case 375: state.show(.direct)
      case 405: state.pointer = [1086, 484]
      case 444...498:
        if frame % 6 == 0 { state.setText(String(sample.prefix((frame - 444) / 6 + 1))) }
      case 569: state.pointer = [1249, 557]
      case 592: state.replay()
      case 675: state.show(.selector)
      case 732: state.pointer = [1092, 429]
      case 829: state.pointer = [1100, 541]
      case 910: state.pointer = [1059, 749]
      case 1041: state.replay(false)
      default: break
      }
      state.tick(1 / 60)
      r.draw(image, state)
      FileHandle.standardOutput.write(bytes(image))
    }
  }
}

// Gallery controls and the embedded study share a mouse. Drive both with
// canvas coordinates to catch a preview whose click targets drift on resize.
func checkGallery(_ r: Renderer) {
  var g = Gallery()
  let view = GalleryView(r)
  let target = r.target(1440, 900)
  func click(_ p: CGPoint) {
    g.point(p)
    g.click()
    g.state.down = nil
  }
  func tap(_ box: CGRect) { click(CGPoint(x: box.midX, y: box.midY)) }
  func clickInPreview(_ x: CGFloat, _ y: CGFloat) {
    let area = g.viewport
    click(CGPoint(x: area.minX + x * area.width / 1440, y: area.minY + y * area.height / 900))
  }
  let presets = GalleryScreen.all.flatMap { $0.states }
  precondition(presets.count == Preset.allCases.count && Set(presets) == Set(Preset.allCases))
  let pages = stride(from: 0, to: 10, by: GalleryLayout.rows).map {
    GalleryLayout.visible($0, count: 10)
  }
  precondition(pages.flatMap(Array.init) == Array(0..<10) && pages.last == 9..<10)
  for (i, screen) in GalleryScreen.all.enumerated() {
    tap(GalleryLayout.thumbnail(i))
    precondition(g.index == i)
    for (preset, box) in g.layout.tabs {
      precondition(box.maxX < 1440)
      if screen.states.count > 1 { tap(box) }
      precondition(g.layout.selected == preset)
      view.draw(target, g)
    }
  }
  g.load(.direct)
  clickInPreview(1060, 479)
  precondition(g.state.focused)
  g.state.setText("TEST")
  precondition(g.layout.selected == .invite)
  clickInPreview(1157, 561)
  precondition(g.state.departure != nil)
  g.state.tick(1.3)
  precondition(g.layout.selected == .play)
  tap(GalleryLayout.thumbnail(0))
  precondition(g.layout.selected == .invite && g.state.invite == "TEST")
  g.nextState(1)
  precondition(g.layout.selected == .selector)
  clickInPreview(1110, 539)
  precondition(g.layout.selected == .rejoin)
  for (action, box) in GalleryLayout.tools {
    tap(box)
    switch action {
    case .ripple: precondition(!g.state.wave[0].isEmpty && g.state.departure == nil)
    case .pause:
      precondition(g.state.paused)
      tap(box)
    case .expand:
      precondition(g.expanded)
      view.draw(target, g)
      let enlarged = bytes(target)
      r.draw(target, g.state)
      precondition(enlarged == bytes(target))
      clickInPreview(1157, 746)
      precondition(g.state.departure != nil)
      g.escape()
      precondition(!g.expanded)
    default: preconditionFailure()
    }
  }
  print("Gallery navigation, state selection and expanded preview passed")
}
