import AppKit

typealias V = SIMD4<Float>
typealias Pt = SIMD2<Float>

enum Page: Int, CaseIterable {
  case direct, selector, play, hand
  var menu: Bool { self == .direct || self == .selector }
  var title: String { ["Direct", "Selector", "In play", "Opening hand"][rawValue] }
}
enum Route: Int, CaseIterable {
  case host, join, rejoin
  var title: String { ["Host game", "Join game", "Rejoin cygnus"][rawValue] }
  var destination: String { ["New game", "Join by invite", "Rejoin cygnus"][rawValue] }
  var y: Float { 307 + Float(rawValue) * 116 }
}
let rail: Float = 874
let mid: Float = 1157
let width: Float = 432
func inside(_ point: Pt, _ box: V) -> Bool {
  abs(point.x - box.x) <= box.z / 2 && abs(point.y - box.y) <= box.w / 2
}
struct Control {
  let index: Int, caption: String, box: V
  var center: Pt { Pt(box.x, box.y) }
  func local(_ point: Pt) -> Pt { (point - center) / box.w }
}
struct Frame {
  var box, options, screen, view, cursor: V
  var events: (V, V, V, V)
}

enum Target: Equatable {
  case field
  case path(Route)
  case action(Int)
  case close, open
}
struct MenuInk: Equatable {
  let page: Page, selected: Route, invite: String, focus: Bool
  let hot: Target?, visible: Bool
}
struct Study {
  var page = Page.direct
  var lastMenu = Page.direct
  var selected = Route.host
  var invite = ""
  var focused = false, visible = true
  var calm = false, follow = true, paused = false, original = true
  var clock: Float = 1.4
  var pointer: Pt = [-500, -500]
  var down: Int?
  var departure: Float?
  var arrival: Float?
  var lastRejoin: Float = -10
  var wave = Array(repeating: [V](), count: 2)
  var hover = [Float](repeating: 0, count: 2)
  var held = [Float](repeating: 0, count: 2)
  var balance: Float = 0
  var hasCode: Bool { !invite.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty }
  var fieldY: Float { page == .direct ? 479 : 641 }
  var showField: Bool { page == .direct || selected == .join }
  var action: Route { page == .direct ? (hasCode ? .join : .host) : selected }
  var available: Bool { action != .join || hasCode }
  var controls: [Control] {
    if !page.menu {
      return [
        Control(
          index: 0, caption: page == .play ? "Take Action" : "Keep 7",
          box: [1276, 789, 250, 48]),
        Control(
          index: 1, caption: page == .play ? "Decline" : "Mulligan",
          box: [1276, 731, 250, 48]),
      ]
    }
    guard visible else { return [] }
    if page == .direct {
      return [
        Control(index: 0, caption: Route.host.title, box: [mid, 295, width, 70]),
        Control(index: 1, caption: Route.join.title, box: [mid, 561, width, 62]),
      ]
    }
    return [Control(index: 0, caption: selected.title, box: [mid, 746, width, 70])]
  }
  var active: Int { page == .direct && hasCode ? 1 : 0 }
  func enabled(_ i: Int) -> Bool {
    if !page.menu { return true }
    return page == .direct ? (i == 0 || hasCode) : available
  }
  func hit(_ point: Pt) -> Target? {
    if page.menu {
      if !visible { return inside(point, [mid, 450, width, 76]) ? .open : nil }
      if inside(point, [1383, 54, 48, 48]) { return .close }
      if showField && inside(point, [mid, fieldY, width, 60]) { return .field }
      if page == .selector {
        for route in Route.allCases where inside(point, [mid, route.y, width, 112]) {
          return .path(route)
        }
      } else if inside(point, [mid, 742, width, 98]) {
        return .path(.rejoin)
      }
    }
    for c in controls where enabled(c.index) && inside(point, c.box) {
      return .action(c.index)
    }
    return nil
  }
  var ink: MenuInk {
    let hit = hit(pointer)
    let hot: Target?
    if case .action = hit { hot = nil } else { hot = hit }
    return MenuInk(
      page: page, selected: selected, invite: invite, focus: focused, hot: hot, visible: visible)
  }
  mutating func resetWaves() {
    hover = [0, 0]
    held = [0, 0]
    down = nil
    wave = [[], []]
  }
  mutating func show(_ new: Page) {
    if new.menu { lastMenu = new }
    page = new
    resetWaves()
    focused = false
    visible = true
    departure = nil
    arrival = nil
    lastRejoin = -10
    balance = hasCode ? 1 : 0
  }
  mutating func setText(_ text: String) {
    invite = String(text.filter { !$0.isNewline && !$0.isASCIIControl }.prefix(256))
    paused = false
  }
  mutating func press(_ i: Int, _ point: Pt) {
    paused = false
    wave[i].append([point.x, point.y, clock, 0])
    if wave[i].count > 4 { wave[i].removeFirst() }
  }
  mutating func replay(_ second: Bool = false) {
    let i = page.menu ? active : (second ? 1 : 0)
    guard enabled(i), visible else { return }
    press(i, Pt(second ? -1.18 : 1.24, 0.05))
  }
  mutating func click() {
    guard departure == nil else { return }
    let target = hit(pointer)
    focused = false
    paused = false
    switch target {
    case .close:
      visible = false
      resetWaves()
    case .open: visible = true
    case .field: focused = true
    case .path(let route):
      if page == .selector {
        selected = route
        focused = route == .join
        resetWaves()
      } else {
        lastRejoin = clock
        if follow { departure = clock - 0.29 }
      }
    case .action(let i):
      guard let c = controls.first(where: { $0.index == i }) else { return }
      down = i
      press(i, c.local(pointer))
      if page.menu && follow { departure = clock }
    case nil: break
    }
  }
  mutating func enter() {
    guard !focused || hasCode else { return }
    guard page.menu, visible, available else {
      replay()
      return
    }
    let before = pointer
    if let c = controls.first(where: { $0.index == active }) {
      pointer = c.center
      click()
      down = nil
      pointer = before
    }
  }
  mutating func escape() {
    if focused {
      focused = false
    } else if !page.menu {
      show(lastMenu)
    } else {
      visible.toggle()
      departure = nil
      resetWaves()
    }
  }
  mutating func tick(_ dt: Float) {
    guard !paused else { return }
    clock += dt
    if let start = departure, clock - start >= 0.79 {
      show(.play)
      arrival = start + 0.79
    }
    let hot = hit(pointer)
    balance += ((hasCode ? 1 : 0) - balance) * (1 - exp(-dt * 10))
    for i in 0...1 {
      hover[i] += ((hot == .action(i) ? 1 : 0) - hover[i]) * (1 - exp(-dt * 15))
      held[i] += ((down == i ? 1 : 0) - held[i]) * (1 - exp(-dt * 26))
    }
  }
  var shade: Float {
    let k: Float
    if let start = departure {
      k = (clock - start - 0.47) / 0.32
    } else if let start = arrival {
      k = 1 - (clock - start) / 0.37
    } else {
      return 0
    }
    let t = min(1, max(0, k))
    return t * t * (3 - 2 * t)
  }
  func frame(_ c: Control, _ w: Int) -> Frame {
    let i = c.index
    var events = Array(repeating: V(0, 0, 10, 0), count: 4)
    var dip: Float = 0
    for (n, e) in wave[i].enumerated() {
      let age = clock - e.z
      events[n] = [e.x, e.y, age, 0]
      if age > 0 && age < 0.55 { dip += 0.029 * sin(age * 19) * exp(-age * 8.3) }
    }
    let scale = 1 + (calm ? Float(0.5) : 1) * (0.013 * hover[i] - 0.021 * held[i] - min(dip, 0.025))
    let p = c.local(pointer)
    let glow: Float = page == .direct ? (i == 0 ? 1 - balance : balance) : (available ? 1 : 0)
    return Frame(
      box: c.box,
      options: [
        page.menu ? 0 : 2, page.menu ? (enabled(i) ? 0 : -1) : Float(i), original ? 1 : 0,
        calm ? 1 : 0,
      ],
      screen: [1440, 900, glow, c.box.z / c.box.w / 4.46], view: [clock, 2, hover[i], held[i]],
      cursor: [p.x, p.y, scale, 1440 / Float(w)],
      events: (events[0], events[1], events[2], events[3]))
  }
}
extension Character {
  fileprivate var isASCIIControl: Bool { asciiValue.map { $0 < 32 || $0 == 127 } ?? false }
}
