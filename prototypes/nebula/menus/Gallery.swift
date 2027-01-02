import AppKit

// A screen owns an ordered set of starting points. Each one opens the actual
// interactive study, including the text field and transitions.
struct GalleryScreen {
  let title: String
  let states: [Preset]
  static let all = [
    GalleryScreen(title: "Multiplayer", states: [.direct, .invite, .selector, .join, .rejoin]),
    GalleryScreen(title: "In play", states: [.play]),
    GalleryScreen(title: "Opening hand", states: [.hand]),
  ]
}

enum Preset: String, CaseIterable {
  case direct = "Direct"
  case invite = "Direct · Invite"
  case selector = "Selector"
  case join = "Selector · Join"
  case rejoin = "Selector · Rejoin"
  case play = "Search your library"
  case hand = "Keep or mulligan"

  init(_ s: Study) {
    switch s.page {
    case .direct: self = s.hasCode ? .invite : .direct
    case .selector:
      switch s.selected {
      case .host: self = .selector
      case .join: self = .join
      case .rejoin: self = .rejoin
      }
    case .play: self = .play
    case .hand: self = .hand
    }
  }

  func load(into s: inout Study) {
    switch self {
    case .direct, .invite:
      s.invite = self == .invite ? "VIOLET-7K2" : ""
      s.show(.direct)
    case .selector, .join, .rejoin:
      s.selected = self == .selector ? .host : (self == .join ? .join : .rejoin)
      s.invite = self == .join ? "VIOLET-7K2" : ""
      s.show(.selector)
    case .play: s.show(.play)
    case .hand: s.show(.hand)
    }
  }
}

enum GalleryAction: Equatable {
  case screen(Int)
  case preset(Preset)
  case browse(Int)
  case pause, ripple, expand
}

// The gallery and each study use 1440 × 900 logical points. One transform
// maps the preview onto the canvas for drawing, hit testing and press origins.
struct GalleryLayout: Equatable {
  static let canvas = CGRect(x: 0, y: 0, width: 1440, height: 900)
  static let preview = CGRect(x: 332, y: 115, width: 1072, height: 670)
  static let rows = 3
  let index: Int
  let selected: Preset
  var hover: GalleryAction?
  let paused: Bool
  var current: GalleryScreen { GalleryScreen.all[index] }

  static func visible(_ index: Int, count: Int) -> Range<Int> {
    let first = index / rows * rows
    return first..<min(count, first + rows)
  }
  var visible: Range<Int> { Self.visible(index, count: GalleryScreen.all.count) }
  static func thumbnail(_ i: Int) -> CGRect {
    CGRect(x: 26, y: 166 + CGFloat(i % rows) * 235, width: 240, height: 150)
  }
  static let tools: [(GalleryAction, CGRect)] = [
    (.ripple, CGRect(x: 1012, y: 35, width: 116, height: 46)),
    (.pause, CGRect(x: 1140, y: 35, width: 124, height: 46)),
    (.expand, CGRect(x: 1276, y: 35, width: 128, height: 46)),
  ]
  var tabs: [(Preset, CGRect)] {
    var x: CGFloat = 424
    let font = NSFont(name: sans, size: 18)!
    return current.states.map { state in
      let w = ceil((state.rawValue as NSString).size(withAttributes: [.font: font]).width) + 39
      defer { x += w + 6 }
      return (state, CGRect(x: x, y: 822, width: w, height: 46))
    }
  }
  static let paging: [(Int, CGRect)] = [
    (-1, CGRect(x: 181, y: 98, width: 42, height: 42)),
    (1, CGRect(x: 225, y: 98, width: 42, height: 42)),
  ]
  func canBrowse(_ step: Int) -> Bool {
    step < 0 ? visible.lowerBound > 0 : visible.upperBound < GalleryScreen.all.count
  }
  func hit(_ p: CGPoint) -> GalleryAction? {
    for i in visible {
      let region = Self.thumbnail(i).insetBy(dx: -10, dy: -9)
      if region.union(region.offsetBy(dx: 0, dy: 45)).contains(p) { return .screen(i) }
    }
    for (direction, box) in Self.paging where box.contains(p) && canBrowse(direction) {
      return .browse(direction)
    }
    for (action, box) in Self.tools where box.contains(p) { return action }
    if p.y > Self.preview.maxY && current.states.count > 1 {
      for (state, box) in tabs where box.contains(p) { return .preset(state) }
    }
    return nil
  }
}

struct Gallery {
  var state = Study()
  var expanded = false
  var pointer = CGPoint(x: -500, y: -500)
  var index: Int { GalleryScreen.all.firstIndex { $0.states.contains(Preset(state)) }! }
  var viewport: CGRect { expanded ? GalleryLayout.canvas : GalleryLayout.preview }
  var layout: GalleryLayout {
    var result = GalleryLayout(
      index: index, selected: Preset(state), hover: nil, paused: state.paused)
    result.hover = result.hit(pointer)
    return result
  }
  var action: GalleryAction? { expanded ? nil : layout.hover }

  mutating func point(_ p: CGPoint) {
    pointer = p
    let area = viewport
    state.pointer =
      area.contains(p)
      ? Pt(
        Float((p.x - area.minX) * 1440 / area.width),
        Float((p.y - area.minY) * 900 / area.height)) : [-500, -500]
  }
  mutating func load(_ preset: Preset) {
    preset.load(into: &state)
    point(pointer)
  }
  mutating func choose(_ i: Int) {
    guard GalleryScreen.all.indices.contains(i), i != index else { return }
    let screen = GalleryScreen.all[i]
    if screen.states.contains(.direct) {
      // Returning via a thumbnail keeps the entered invite, just like Escape.
      state.show(state.lastMenu)
      point(pointer)
    } else {
      load(screen.states[0])
    }
  }
  mutating func nextState(_ step: Int) {
    let states = GalleryScreen.all[index].states
    guard states.count > 1, let current = states.firstIndex(of: Preset(state)) else { return }
    load(states[(current + step + states.count) % states.count])
  }
  mutating func focus() {
    expanded.toggle()
    point(pointer)
  }
  mutating func escape() {
    if expanded { focus() } else { state.escape() }
  }
  mutating func click() {
    if viewport.contains(pointer) {
      state.click()
      return
    }
    switch action {
    case .screen(let i): choose(i)
    case .preset(let value): load(value)
    case .browse(let step): choose(layout.visible.lowerBound + step * GalleryLayout.rows)
    case .ripple: state.replay()
    case .pause: state.paused.toggle()
    case .expand: focus()
    case nil: state.focused = false
    }
  }
}
