import AppKit

private struct Grain {
    var seed: UInt32
    mutating func next() -> CGFloat {
        seed = seed &* 1_664_525 &+ 1_013_904_223
        return CGFloat(seed >> 8) / 16_777_216
    }
}

extension Artwork {
    func gradient(_ top: Int, _ bottom: Int, _ y0: CGFloat, _ y1: CGFloat, _ alpha: CGFloat = 1) {
        let colors = [color(top, alpha).cgColor, color(bottom, alpha).cgColor]
        let g = CGGradient(colorsSpace: colorSpace, colors: colors as CFArray, locations: [0, 1])!
        ctx.drawLinearGradient(
            g, start: CGPoint(x: 0, y: y0), end: CGPoint(x: 0, y: y1),
            options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
    }
    func picker(_ style: Int) {
        for i in 0..<3 {
            let x = selectorX[i]
            let y = footerY
            let frame = CGRect(x: x - 71, y: y - 25, width: 142, height: 50)
            let selected = i == style
            box(frame, 10, selected ? 0x231B3A : 0x09091A, 0.89)
            box(frame, 10, selected ? gold : lavender, selected ? 0.92 : 0.37, stroke: 1)
            symbol(x - 42, y, i, 0.34)
            text(styles[i], x + 14, y, 17, selected ? ivory : 0xC8C8DB)
        }
    }
    func menu(_ style: Int) {
        ctx.saveGState()
        ctx.translateBy(x: 720, y: 403)
        for side: CGFloat in [-1, 1] {
            ctx.saveGState()
            ctx.scaleBy(x: side, y: 1)
            for a in 0...68 {
                let t = CGFloat(a - 34) * 0.021
                let radius: CGFloat = a % 4 == 2 ? 232 : 228
                let x = cos(t)
                let y = sin(t)
                line(x * 224, y * 224, x * radius, y * radius, 0.86, ivory, 0.66 - 0.61 * pow(abs(t) * 1.4, 2))
            }
            for dy: CGFloat in [-1, 1] {
                ctx.setStrokeColor(color(ivory, 0.57).cgColor)
                ctx.setLineWidth(0.84)
                ctx.addArc(center: .zero, radius: 218, startAngle: 0, endAngle: dy * 0.785, clockwise: dy < 0)
                ctx.strokePath()
            }
            star(218, 0, 12, ivory)
            ctx.restoreGState()
        }
        emblem(0, -83, 29)
        text("VELLUM", 0, -14, 54, ivory, font: titleFont, tracking: 10, shadow: true)
        line(-103, 33, -12, 33, 0.95, ivory, 0.78)
        line(12, 33, 103, 33, 0.95, ivory, 0.78)
        diamond(0, 33, 4.8, ivory)
        ctx.restoreGState()
        picker(style)
    }
    func tree(_ x: CGFloat, _ y: CGFloat, _ h: CGFloat, _ ink: Int) {
        ctx.setFillColor(color(ink).cgColor)
        ctx.move(to: CGPoint(x: x, y: y - h))
        for s: CGFloat in [1, -1] {
            let range = s > 0 ? [1, 2, 3, 4, 5, 6] : [6, 5, 4, 3, 2, 1]
            for j in range {
                let t = CGFloat(j) / 6
                let w = h * t * 0.21 * s
                let points = [
                    CGPoint(x: x + w, y: y - h * (1 - t)), CGPoint(x: x + w * 0.35, y: y - h * (1.10 - t)),
                ]
                ctx.addLines(between: s > 0 ? points : Array(points.reversed()))
            }
        }
        ctx.fillPath()
    }
    // Each card has its own little sky and a deterministic mountain line.
    func painting(_ index: Int) {
        let palette = [
            [0x122F48, 0xA2EBD5, 0x234557, 0x111E32],
            [0x572941, 0xFFB571, 0x873C41, 0x321D31],
            [0x22265A, 0xB3C7FF, 0x394475, 0x101C35],
            [0x442366, 0xF3A6ED, 0x713A7E, 0x23193B],
            [0x2F5466, 0xF6DE90, 0x867054, 0x253C3D],
            [0x243534, 0xDBE6AD, 0x477E6A, 0x0E3336],
        ][index % 6]
        var rand = Grain(seed: UInt32(5371 * index + 516))
        gradient(palette[0], palette[1], -56, 13)
        for _ in 0..<47 {
            circle(rand.next() * 100 - 50, rand.next() * 70 - 60, rand.next() * 0.83, ivory, rand.next())
        }
        let sunX = rand.next() * 50 - 25
        let sunY = -12 - rand.next() * 16
        let moon = 6 + rand.next() * 10
        for i in 1...12 { circle(sunX, sunY, moon + CGFloat(i) * 1.5, palette[1], 0.045) }
        circle(sunX, sunY, moon, ivory, 0.93)
        if index % 3 == 0 {
            circle(sunX - 1.3, sunY - 1.5, moon * 0.96, palette[0], 0.94)
            star(sunX + moon * 0.61, sunY + moon * 0.78, 5, ivory)
        }
        for j in 0..<3 {
            let step = CGFloat(j)
            var h = CGFloat.zero
            ctx.move(to: CGPoint(x: -55, y: 45))
            for x in -55...55 {
                let u = CGFloat(x)
                h = 0.89 * h + 4.6 * (rand.next() - 0.5)
                let y = 10 + step * 7 - abs(u + 12 * sin(step * 2.1)) * 0.63 + h
                ctx.addLine(to: CGPoint(x: u, y: y))
            }
            ctx.addLine(to: CGPoint(x: 55, y: 45))
            ctx.setFillColor(color(j == 2 ? palette[3] : palette[2], j == 0 ? 0.63 : 1).cgColor)
            ctx.fillPath()
        }
        ctx.saveGState()
        ctx.clip(to: CGRect(x: -55, y: 20, width: 110, height: 56))
        gradient(palette[2], palette[3], 20, 64)
        for _ in 0..<122 {
            let y = rand.next() * 39
            let x = sunX * 0.6 + (rand.next() - 0.5) * (14 + y * 1.6)
            line(x, y + 20, x + 1 + rand.next() * 7, y + 20, rand.next() * 1.1, palette[1], rand.next() * 0.7)
        }
        ctx.restoreGState()
        for side: CGFloat in [-1, 1] {
            for _ in 0..<39 {
                let u = rand.next()
                let x = side * (18 + u * 32)
                let y = 62 - u * 26
                tree(x, y, 6 + rand.next() * u * 56, palette[3])
                box(CGRect(x: x - 3, y: y - 1, width: 7, height: 43), 0, palette[3], 1)
            }
        }
        if index % 2 == 1 {
            let x: CGFloat = sunX > 0 ? -17 : 18
            for j in -3...3 {
                let dx = CGFloat(j) * 3.2
                let y: CGFloat = -30 + abs(dx) * 1.67 + rand.next() * 13
                box(CGRect(x: x + dx - 1.9, y: y, width: 3.8, height: 20 - y), 0, palette[3], 1)
                diamond(x + dx, y, 2.5, palette[3])
                line(x + dx, y, x + dx, y - 9, 0.84, palette[3], 1)
                for k in 0..<5 {
                    if rand.next() > 0.5 { circle(x + dx, y + CGFloat(k) * 4 + 4, 0.58, 0xFFDB89) }
                }
            }
        }
    }

    func card(
        _ x: CGFloat, _ y: CGFloat, _ angle: CGFloat, _ index: Int, _ size: CGFloat = 1,
        back: Bool = false, stats: String = ""
    ) {
        ctx.saveGState()
        ctx.translateBy(x: x, y: y)
        ctx.rotate(by: angle)
        ctx.scaleBy(x: size, y: size)
        let edge = CGRect(x: -50, y: -70, width: 100, height: 140)
        ctx.saveGState()
        ctx.setShadow(
            offset: CGSize(width: 0, height: -5 * size), blur: 9 * size, color: color(0x020415, 0.89).cgColor)
        box(edge, 6, 0x090912, 1)
        ctx.restoreGState()
        box(edge.insetBy(dx: 1.4, dy: 1.4), 5, 0x75727C, 0.64, stroke: 1.1)
        ctx.saveGState()
        let inner = edge.insetBy(dx: 4, dy: 4)
        ctx.addPath(CGPath(roundedRect: inner, cornerWidth: 3, cornerHeight: 3, transform: nil))
        ctx.clip()
        if back {
            gradient(0x171632, 0x291D4C, -70, 64)
            for i in 0..<5 {
                let r = CGFloat(i)
                circle(0, 0, 21 + 6 * r, 0xDCC094, 0.28, stroke: 0.85)
            }
            for sign: CGFloat in [-1, 1] {
                circle(0, 88 * sign, 68, gold, 0.44, stroke: 0.82)
                diamond(0, 54 * sign, 3, gold)
            }
            emblem(0, 0, 22)
        } else {
            painting(index)
            box(CGRect(x: -46, y: -66, width: 92, height: 18), 0, 0x080712, 0.69)
            let names = ["Mistvale", "Ember Peak", "Stargazer", "Nightfall", "Sunspire", "Quiet Grove"]
            text(names[index % 6], -38, -57, 10.7, ivory, font: "Baskerville-SemiBold", left: true)
            star(36, -57, 4.9, ivory)
            if !stats.isEmpty {
                box(CGRect(x: 6, y: 42, width: 40, height: 21), 3, 0x17121F, 0.91)
                box(CGRect(x: 6, y: 42, width: 40, height: 21), 3, gold, 0.9, stroke: 0.8)
                text(stats, 26, 52, 14, ivory, font: "Baskerville-SemiBold")
            }
        }
        ctx.restoreGState()
        box(inner, 3, gold, 0.67, stroke: 0.85)
        ctx.restoreGState()
    }
    func deck(_ x: CGFloat, _ y: CGFloat) {
        for i in 0..<5 {
            let dy = CGFloat(i) * 2.1
            box(CGRect(x: x - 45, y: y - 55 - dy, width: 90, height: 126), 6, 0x090713, 1)
            box(CGRect(x: x - 44, y: y - 54 - dy, width: 88, height: 124), 6, 0xB0B1AA, 0.54, stroke: 0.81)
        }
        card(x, y, -0.02, 0, 0.91, back: true)
    }
    func life(_ y: CGFloat, _ value: String, _ tint: Int) {
        ctx.saveGState()
        ctx.translateBy(x: 720, y: y)
        for s: CGFloat in [-1, 1] {
            line(46 * s, 0, 121 * s, 0, 1, gold, 0.67)
            diamond(125 * s, 0, 3.6, gold)
            star(83 * s, 0, 7, tint)
        }
        circle(0, 0, 50, 0x0D0D20, 0.90)
        circle(0, 0, 47, gold, 0.86, stroke: 1.1)
        circle(0, 0, 39, tint, 0.58, stroke: 1)
        for k in 0..<60 {
            let a = CGFloat(k) * CGFloat.pi / 30
            let r: CGFloat = k % 5 == 0 ? 40 : 42
            line(r * cos(a), r * sin(a), 45 * cos(a), 45 * sin(a), 1, gold, 0.68)
        }
        text(value, 0, -1, 36, ivory, font: "Baskerville-SemiBold")
        ctx.restoreGState()
    }

    func table(_ style: Int) {
        for s: CGFloat in [-1, 1] {
            let x: CGFloat = 720 + s * 505
            line(720 + s * 23, 451, 720 + s * 664, 451, 1, gold, 0.66)
            line(x, 445, x + s * 141, 445, 0.75, gold, 0.44)
            line(x, 457, x + s * 141, 457, 0.75, gold, 0.44)
            diamond(x - s * 7, 451, 4.2, ivory, 0.8)
            for j in -25...25 {
                let a = CGFloat(j) * 0.033
                let r: CGFloat = j % 5 == 0 ? 230 : 235
                line(
                    720 + s * r * cos(a), 451 + r * sin(a), 720 + s * 241 * cos(a), 451 + 241 * sin(a), 0.95,
                    ivory, 0.35)
            }
        }
        emblem(720, 451, 18)
        deck(1318, 235)
        deck(124, 665)
        for i in 0..<3 {
            let u = CGFloat(i)
            card(1001 + u * 64, 246 - u * 2, .pi / 2, 4, 0.88)
            card(306 + u * 64, 656 - u * 2, 0, 0, 0.9)
        }
        card(720, 345, 0, 1, 1.05, stats: "3/2")
        card(648, 559, 0, 2, 1.05, stats: "2/3")
        card(792, 559, 0, 5, 1.05, stats: "1/1")
        life(183, "17", 0xDD896F)
        life(712, "20", 0xA8DCFF)
        for (i, index) in [0, 4, 3, 2, 5].enumerated() {
            let t = CGFloat(i - 2)
            card(809 + t * 82, 879 + t * t * 8.4, t * 0.123, index, 1.4)
        }
        text("End Turn", 1250, 786, 18, ivory, font: sans, alpha: 0.93, shadow: true)
        picker(style)
    }
}
