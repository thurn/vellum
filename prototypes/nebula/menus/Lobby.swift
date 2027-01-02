import AppKit

private let pearl = 0xE0D5FF
private let mist = 0xA59BBF

extension Artwork {
  func wash(_ x: CGFloat, _ y: CGFloat, _ rx: CGFloat, _ ry: CGFloat, _ rgb: Int, _ amount: CGFloat)
  {
    ctx.saveGState()
    ctx.translateBy(x: x, y: y)
    ctx.scaleBy(x: rx, y: ry)
    let colors = [
      color(rgb, amount).cgColor, color(rgb, amount * 0.40).cgColor, color(rgb, 0).cgColor,
    ]
    let g = CGGradient(
      colorsSpace: colorSpace, colors: colors as CFArray, locations: [0, 0.47, 1])!
    ctx.drawRadialGradient(
      g, startCenter: .zero, startRadius: 0, endCenter: .zero, endRadius: 1, options: [])
    ctx.restoreGState()
  }
  func rule(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ rgb: Int = gold, _ opacity: CGFloat = 0.65)
  {
    let colors = [color(rgb, 0).cgColor, color(rgb, opacity).cgColor, color(rgb, 0).cgColor]
    let g = CGGradient(colorsSpace: colorSpace, colors: colors as CFArray, locations: [0, 0.5, 1])!
    ctx.saveGState()
    ctx.clip(to: CGRect(x: x - w / 2, y: y - 0.5, width: w, height: 1))
    ctx.drawLinearGradient(
      g, start: CGPoint(x: x - w / 2, y: y), end: CGPoint(x: x + w / 2, y: y), options: [])
    ctx.restoreGState()
  }
  func gildedStar(_ x: CGFloat, _ y: CGFloat, _ size: CGFloat, _ rgb: Int = pearl) {
    wash(x, y, size * 2.75, size * 2.75, rgb, 0.28)
    wash(x, y, size * 7, size * 0.69, rgb, 0.22)
    star(x, y, size, ivory)
  }
  func vista() {
    let x: CGFloat = 437
    let y: CGFloat = 389
    ctx.saveGState()
    ctx.clip(to: CGRect(x: 0, y: 0, width: 874, height: 900))
    // The graduations sit outside the eclipse and fade before the mountains.
    ctx.saveGState()
    ctx.translateBy(x: x, y: y)
    ctx.setStrokeColor(color(0xFFE3BB, 0.51).cgColor)
    for (radius, start, end) in [
      (CGFloat(235), -206.0, 26.0), (CGFloat(242), -201.0, 21.0), (CGFloat(299), -188.0, 8.0),
    ] {
      ctx.setLineWidth(radius == 235 ? 1.05 : 0.60)
      ctx.addArc(
        center: .zero, radius: radius, startAngle: start * .pi / 180, endAngle: end * .pi / 180,
        clockwise: false)
      ctx.strokePath()
    }
    for i in -41...41 {
      let a = CGFloat(i) * CGFloat.pi / 66
      let end: CGFloat = i % 11 == 0 ? 261 : (i % 3 == 0 ? 251 : 246)
      line(
        242 * sin(a), -242 * cos(a), end * sin(a), -end * cos(a), i % 11 == 0 ? 1.12 : 0.86,
        0xFFE9C8, i % 3 == 0 ? 0.81 : 0.52)
      if i % 11 == 0 && i != 0 {
        circle(263 * sin(a), -263 * cos(a), 2.6, gold, 0.86)
        circle(263 * sin(a), -263 * cos(a), 6.3, ivory, 0.49, stroke: 0.7)
      }
    }
    for a in [-1.62, -0.82, -0.51, 0.0, 0.65, 1.34] as [CGFloat] {
      let r: CGFloat = a == 0 ? 8 : 4.2
      star(299 * sin(a), -299 * cos(a), r, ivory, 0.9)
    }
    line(0, -323, 0, -251, 0.8, gold, 0.7)
    circle(0, -273, 7, 0x170C2A)
    circle(0, -273, 6.4, gold, 0.91, stroke: 1)
    diamond(0, -273, 3.4, gold)
    ctx.restoreGState()
    emblem(x, y - 72, 30)
    text("VELLUM", x + 4, y + 1, 58, ivory, font: titleFont, tracking: 9.2, shadow: true)
    rule(x, y + 61, 302, gold, 0.85)
    diamond(x, y + 61, 5, ivory)
    // Layers of nearby pines give the water a definite shore.
    var seed: UInt32 = 88
    func random() -> CGFloat {
      seed = seed &* 1_664_525 &+ 1_013_904_223
      return CGFloat(seed >> 8) / 16_777_216
    }
    func pine(_ cx: CGFloat, _ floor: CGFloat, _ h: CGFloat) {
      ctx.move(to: CGPoint(x: cx, y: floor - h))
      let bend = (random() - 0.5) * 0.07 * h
      for sign: CGFloat in [1, -1] {
        for k in 1...23 {
          let t = sign > 0 ? CGFloat(k) / 23 : CGFloat(24 - k) / 23
          let y = floor - h + t * h
          let w = h * (0.045 + random() * 0.081) * t
          let trunk = cx + t * bend
          let out = CGPoint(x: trunk + sign * w, y: y)
          let inside = CGPoint(x: trunk + sign * w * 0.26, y: y - h * (0.042 + random() * 0.024))
          ctx.addLine(to: sign > 0 ? inside : out)
          ctx.addLine(to: sign > 0 ? out : inside)
        }
      }
      ctx.closePath()
      ctx.fillPath()
    }
    for side: CGFloat in [-1, 1] {
      for layer in 0...2 {
        let z = CGFloat(layer)
        let ink = [0x17112B, 0x0E0A1F, 0x080716][layer]
        ctx.setFillColor(color(ink).cgColor)
        var bottom = [CGPoint]()
        for i in 0...108 {
          let x = CGFloat(i) * 3.58
          let f = x / 383
          let j: CGFloat = side < 0 ? 0 : 14
          let floor = 690 + 221 * f + 38 * z + 15 * sin(f * 9 + z * 3 + side) + j
          let h = (1.03 - f) * (21 + random() * 94) * (0.54 + z * 0.51)
          let u = side < 0 ? x : 874 - x
          pine(u, floor + 2, h)
          bottom.append(CGPoint(x: u, y: floor - 6))
        }
        ctx.addLines(between: bottom)
        ctx.addLine(to: CGPoint(x: bottom.last!.x, y: 934))
        ctx.addLine(to: CGPoint(x: bottom.first!.x, y: 934))
        ctx.closePath()
        ctx.fillPath()
      }
    }
    ctx.restoreGState()
    let edge = CGFloat(rail)
    line(edge, 0, edge, 900, 1.35, gold, 0.84)
    for side: CGFloat in [-1, 1] {
      let y = 450 + side * 222
      wash(edge, y, 9, 206, 0xEFCEFF, 0.23)
      line(edge + 6, y - side * 113, edge + 6, y + side * 189, 0.72, pearl, 0.36)
      diamond(edge, y, 3.1, ivory, 0.9)
      star(edge, 450 + side * 83, 4, gold)
    }
    wash(edge, 450, 64, 190, 0x9660FF, 0.40)
    wash(edge, 450, 5, 140, 0xF9D7C1, 0.87)
    diamond(edge, 450, 15, gold)
    diamond(edge, 450, 13, 0x211634)
    gildedStar(edge, 450, 9.4)
  }

  func chain(_ x: CGFloat, _ y: CGFloat, _ tint: Int) {
    ctx.saveGState()
    ctx.translateBy(x: x, y: y)
    ctx.rotate(by: -CGFloat.pi / 4)
    for xx: CGFloat in [-15, 1] {
      box(CGRect(x: xx, y: -5, width: 14, height: 10), 5, tint, 0.9, stroke: 2.25)
    }
    line(-6, 0, 6, 0, 2.3, tint)
    ctx.restoreGState()
  }

  func constellation(_ x: CGFloat, _ y: CGFloat, _ kind: Route, _ tint: Int, _ selected: Bool) {
    ctx.saveGState()
    ctx.translateBy(x: x, y: y)
    let lit: CGFloat = selected ? 1 : 0.74
    wash(0, 0, 55, 47, 0x9665FF, selected ? 0.35 : 0.13)
    circle(0, 0, 28, tint, 0.36 * lit, stroke: 0.88)
    if kind == .host {
      for i in 0..<16 {
        ctx.rotate(by: .pi / 8)
        line(0, 23, 0, i % 4 == 0 ? 30 : 26, 0.9, tint, 0.61)
      }
      circle(0, 0, 14, tint, 0.82, stroke: 1.12)
      ctx.saveGState()
      ctx.rotate(by: .pi / 4)
      star(0, 0, 14, tint, 0.83)
      ctx.restoreGState()
      star(0, 0, 23, ivory)
      circle(0, 0, 2.7, 0x392B5C)
    } else if kind == .join {
      ctx.rotate(by: -CGFloat.pi / 7)
      for side: CGFloat in [-1, 1] {
        circle(side * 9, 0, 13.6, tint, 0.94, stroke: 1.4)
        star(side * 12, 0, 6.4, ivory)
      }
      circle(0, 0, 2.1, ivory)
    } else {
      let points: [CGPoint] = [
        .init(x: 14, y: -21), .init(x: 5, y: -7), .init(x: -5, y: 6), .init(x: -14, y: 21),
        .init(x: -19, y: -13), .init(x: -7, y: -12), .init(x: 17, y: 2), .init(x: 26, y: 9),
      ]
      for (a, b) in [(0, 1), (1, 2), (2, 3), (4, 5), (5, 1), (1, 6), (6, 7)] {
        line(points[a].x, points[a].y, points[b].x, points[b].y, 1.13, tint, 0.88)
      }
      for (i, p) in points.enumerated() {
        if i == 1 || i == 3 {
          gildedStar(p.x, p.y, i == 1 ? 7.7 : 5.2)
        } else {
          circle(p.x, p.y, 2.23, ivory)
        }
      }
    }
    ctx.restoreGState()
  }
  func arrow(_ x: CGFloat, _ y: CGFloat, _ rgb: Int) {
    line(x - 15, y, x + 7, y, 1.6, rgb)
    for s: CGFloat in [-1, 1] { line(x + 7, y, x, y + 7 * s, 1.6, rgb) }
  }
  func entry(_ menu: MenuInk, _ cy: CGFloat) {
    let x = CGFloat(mid)
    let left = x - CGFloat(width) / 2
    let field = CGRect(x: left, y: cy - 30, width: CGFloat(width), height: 60)
    let lit = menu.focus || menu.hot == .field
    if lit { wash(x, cy, 276, 59, 0x7548EA, 0.27) }
    box(field, 10, 0x080815, 0.85)
    box(field, 10, lit ? pearl : 0x817B9E, lit ? 0.84 : 0.69, stroke: lit ? 1.45 : 1.15)
    chain(left + 33, cy, lit ? ivory : pearl)
    let font = NSFont(name: sans, size: 20)!
    let value = menu.invite
    ctx.saveGState()
    ctx.clip(to: CGRect(x: left + 61, y: cy - 25, width: 350, height: 50))
    let w = (value as NSString).size(withAttributes: [.font: font]).width
    let tx = left + 62 - max(0, w - 340)
    if value.isEmpty {
      text("Invite link or code", tx, cy, 20, 0xA89FBD, alpha: menu.focus ? 0.53 : 0.92, left: true)
    } else {
      text(value, tx, cy, 20, ivory, left: true)
    }
    if menu.focus { line(tx + w + 1.6, cy - 13, tx + w + 1.6, cy + 13, 1.42, pearl) }
    ctx.restoreGState()
  }

  func lobby(_ menu: MenuInk) {
    let x = CGFloat(mid)
    ctx.setLineCap(.round)
    if !menu.visible {
      wash(x, 450, 224, 65, 0x864AE4, menu.hot == .open ? 0.51 : 0.18)
      text("Multiplayer", x, 450, 38, ivory, font: titleFont)
      rule(x, 490, 386)
      arrow(x + 148, 450, gold)
      return
    }
    let hot = menu.hot == .close
    if hot { wash(1383, 54, 42, 42, 0x9F80FF, 0.31) }
    circle(1383, 54, 18, hot ? ivory : mist, 0.55, stroke: 1)
    line(1377, 48, 1389, 60, 1.68, ivory, 0.89)
    line(1377, 60, 1389, 48, 1.68, ivory, 0.89)
    text("Multiplayer", x, 143, 57, ivory, font: titleFont, tracking: 0.72, shadow: true)
    rule(x, 207, 495, pearl, 0.77)
    wash(x, 207, 129, 17, 0x8558F8, 0.46)
    gildedStar(x, 207, 13)
    for s: CGFloat in [-1, 1] { diamond(x + s * 47, 207, 2.3, pearl, 0.94) }
    if menu.page == .direct {
      text("Have an invite?", x, 402, 26, pearl, font: "Baskerville-SemiBold")
      for s: CGFloat in [-1, 1] { rule(x + s * 160, 404, 111, lavender, 0.53) }
      entry(menu, 479)
      let isHot = menu.hot == .path(.rejoin)
      if isHot { wash(x, 742, 239, 67, 0x8B58EB, 0.26) }
      rule(x, 676, 458, lavender, 0.52)
      constellation(x - 158, 742, .rejoin, pearl, isHot)
      text(
        "Rejoin cygnus", x - 103, 740, 29, isHot ? ivory : pearl, font: "Baskerville-SemiBold",
        left: true)
      arrow(x + 166, 742, isHot ? ivory : gold)
      rule(x, 807, 458, lavender, 0.52)
    } else {
      for route in Route.allCases {
        let y = CGFloat(route.y)
        let selected = menu.selected == route
        let hot = menu.hot == .path(route)
        if selected || hot {
          wash(x, y, 294, 74, 0x9569FF, selected ? 0.28 : 0.14)
          wash(x - 151, y, 91, 62, 0x8863EF, selected ? 0.24 : 0.11)
        }
        constellation(x - 165, y, route, selected ? gold : pearl, selected)
        text(
          route.destination, x - 105, y - 1, 30, selected || hot ? ivory : pearl,
          font: selected ? "Baskerville-SemiBold" : titleFont, left: true)
        let n = x + 178
        diamond(n, y, 10.6, selected ? gold : mist, selected ? 1 : 0.69)
        diamond(n, y, 8.8, 0x130E24)
        if selected { gildedStar(n, y, 8.4) } else if hot { diamond(n, y, 4, pearl) }
        if route != .rejoin { rule(x, y + 58, 464, lavender, 0.42) }
      }
      if menu.selected == .join { entry(menu, 641) }
    }
  }
}
