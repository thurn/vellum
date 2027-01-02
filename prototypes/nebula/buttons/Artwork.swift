import AppKit
import Metal

let gold = 0xE5C796
let ivory = 0xFFF3DF
let lavender = 0xAAABC4
let titleFont = "Baskerville"
let sans = "AvenirNext-Medium"
let styles = ["Veil", "Eclipse", "Pulsar"]
let modes = ["Buttons", "Menu", "In Game"]
let tabX: [CGFloat] = [576, 720, 865]
let selectorX: [CGFloat] = [128, 286, 455]
let centerY: [CGFloat] = [231, 446, 661]
let barY: CGFloat = 58
let footerY: CGFloat = 828

func color(_ rgb: Int, _ opacity: CGFloat = 1) -> NSColor {
    NSColor(
        srgbRed: CGFloat((rgb >> 16) & 255) / 255, green: CGFloat((rgb >> 8) & 255) / 255,
        blue: CGFloat(rgb & 255) / 255, alpha: min(1, max(opacity, 0)))
}

struct Artwork {
    let ctx: CGContext

    func text(
        _ str: String, _ x: CGFloat, _ y: CGFloat, _ size: CGFloat, _ rgb: Int,
        font name: String = sans, alpha: CGFloat = 1, tracking: CGFloat = 0,
        left: Bool = false, shadow: Bool = false
    ) {
        let font = NSFont(name: name, size: size) ?? NSFont.systemFont(ofSize: size)
        var attr: [NSAttributedString.Key: Any] = [
            .font: font, .foregroundColor: color(rgb, alpha), .kern: tracking,
        ]
        if shadow {
            let s = NSShadow()
            s.shadowOffset = CGSize(width: 0, height: -size * 0.039)
            s.shadowBlurRadius = size * 0.096
            s.shadowColor = color(0x120323, 0.95)
            attr[.shadow] = s
        }
        let string = NSAttributedString(string: str, attributes: attr)
        let w = string.size().width - tracking
        let top = y - font.ascender + font.capHeight / 2
        string.draw(at: CGPoint(x: left ? x : x - w / 2, y: top))
    }
    func line(
        _ x: CGFloat, _ y: CGFloat, _ x2: CGFloat, _ y2: CGFloat,
        _ width: CGFloat = 1, _ rgb: Int = gold, _ opacity: CGFloat = 1
    ) {
        ctx.setStrokeColor(color(rgb, opacity).cgColor)
        ctx.setLineWidth(width)
        ctx.move(to: CGPoint(x: x, y: y))
        ctx.addLine(to: CGPoint(x: x2, y: y2))
        ctx.strokePath()
    }
    func circle(
        _ x: CGFloat, _ y: CGFloat, _ r: CGFloat, _ rgb: Int = gold,
        _ alpha: CGFloat = 1, stroke: CGFloat = 0
    ) {
        let box = CGRect(x: x - r, y: y - r, width: 2 * r, height: 2 * r)
        if stroke > 0 {
            ctx.setStrokeColor(color(rgb, alpha).cgColor)
            ctx.setLineWidth(stroke)
            ctx.strokeEllipse(in: box)
        } else {
            ctx.setFillColor(color(rgb, alpha).cgColor)
            ctx.fillEllipse(in: box)
        }
    }
    func box(_ frame: CGRect, _ r: CGFloat, _ rgb: Int, _ alpha: CGFloat, stroke: CGFloat = 0) {
        let path = CGPath(roundedRect: frame, cornerWidth: r, cornerHeight: r, transform: nil)
        ctx.addPath(path)
        if stroke > 0 {
            ctx.setStrokeColor(color(rgb, alpha).cgColor)
            ctx.setLineWidth(stroke)
            ctx.strokePath()
        } else {
            ctx.setFillColor(color(rgb, alpha).cgColor)
            ctx.fillPath()
        }
    }
    func diamond(_ x: CGFloat, _ y: CGFloat, _ size: CGFloat, _ rgb: Int = gold, _ alpha: CGFloat = 1) {
        ctx.saveGState()
        ctx.translateBy(x: x, y: y)
        ctx.rotate(by: .pi / 4)
        ctx.setFillColor(color(rgb, alpha).cgColor)
        ctx.fill(CGRect(x: -size * 0.7, y: -size * 0.7, width: size * 1.4, height: size * 1.4))
        ctx.restoreGState()
    }
    func star(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat, _ rgb: Int = gold, _ alpha: CGFloat = 1) {
        ctx.saveGState()
        ctx.translateBy(x: x, y: y)
        ctx.scaleBy(x: r, y: r)
        ctx.move(to: CGPoint(x: 0, y: -1))
        ctx.addQuadCurve(to: CGPoint(x: 0.8, y: 0), control: CGPoint(x: 0.066, y: -0.09))
        ctx.addQuadCurve(to: CGPoint(x: 0, y: 1), control: CGPoint(x: 0.066, y: 0.09))
        ctx.addQuadCurve(to: CGPoint(x: -0.8, y: 0), control: CGPoint(x: -0.066, y: 0.09))
        ctx.addQuadCurve(to: CGPoint(x: 0, y: -1), control: CGPoint(x: -0.066, y: -0.09))
        ctx.setFillColor(color(rgb, alpha).cgColor)
        ctx.fillPath()
        ctx.restoreGState()
    }
    func emblem(_ x: CGFloat, _ y: CGFloat, _ r: CGFloat) {
        ctx.saveGState()
        ctx.translateBy(x: x, y: y)
        ctx.scaleBy(x: r / 24, y: r / 24)
        circle(0, 0, 16, gold, 0.84, stroke: 1)
        for s: CGFloat in [-1, 1] {
            ctx.saveGState()
            ctx.rotate(by: s * .pi / 4)
            star(0, 0, 16, gold, 0.78)
            ctx.restoreGState()
        }
        star(0, 0, 28, ivory)
        circle(0, 0, 3, 0x211732)
        circle(16, -14, 1.6, ivory)
        circle(-16, 14, 1.6, ivory)
        ctx.restoreGState()
    }

    func symbol(_ x: CGFloat, _ y: CGFloat, _ style: Int, _ size: CGFloat = 1) {
        ctx.saveGState()
        ctx.translateBy(x: x, y: y)
        ctx.scaleBy(x: size, y: size)
        let tint = [0xD7B5FF, 0xF4BA89, 0x9FC9FF][style]
        circle(0, 0, 38, tint, 0.25, stroke: 0.8)
        for j in 0..<32 {
            let theta = CGFloat(j) * CGFloat.pi / 16
            let start: CGFloat = j % 4 == 0 ? 40 : 41
            line(
                cos(theta) * start, sin(theta) * start, cos(theta) * 43, sin(theta) * 43, 0.87, tint,
                j % 4 == 0 ? 0.78 : 0.33)
        }
        switch style {
        case 0:
            for j in 0...3 {
                let t = CGFloat(j)
                let y = t * 5 - 7.5
                ctx.setLineWidth(j == 1 ? 2 : 1.2)
                ctx.setStrokeColor(color(tint, 1 - t * 0.115).cgColor)
                ctx.move(to: CGPoint(x: -31, y: y + 8))
                ctx.addCurve(
                    to: CGPoint(x: 31, y: y - 8), control1: CGPoint(x: -7, y: y - 30),
                    control2: CGPoint(x: 7, y: y + 30))
                ctx.strokePath()
            }
            star(-7, -19, 7.5, ivory)
            star(8, 19, 5, tint)
        case 1:
            ctx.rotate(by: -0.32)
            circle(0, 0, 18, tint, 0.87, stroke: 1.5)
            ctx.setLineWidth(1.3)
            ctx.setStrokeColor(color(tint).cgColor)
            ctx.strokeEllipse(in: CGRect(x: -33, y: -6, width: 66, height: 12))
            ctx.setLineWidth(2.7)
            ctx.addArc(
                center: .zero, radius: 15.7, startAngle: .pi * 1.13, endAngle: .pi * 1.73, clockwise: false)
            ctx.strokePath()
            star(-21, -6, 6.8, ivory)
            circle(23, 11, 2.2, tint)
        default:
            for i in 0..<12 {
                let a = CGFloat(i) * CGFloat.pi / 6
                let d: CGFloat = i % 3 == 0 ? 32 : 22
                line(7 * cos(a), 7 * sin(a), d * cos(a), d * sin(a), 1.4, tint, 0.91)
            }
            star(0, 0, 26, tint)
            star(0, 0, 13, ivory)
            star(20, -18, 6, ivory)
            star(-20, 16, 4, ivory)
        }
        ctx.restoreGState()
    }

    func header(_ mode: Int, _ paused: Bool, _ speed: Int, _ calm: Bool) {
        emblem(76, barY, 22)
        text("Nebula", 115, barY, 39, ivory, font: titleFont, tracking: 0.45, left: true)
        for i in 0..<3 {
            let active = i == mode
            text(
                modes[i], tabX[i], barY, 19, active ? ivory : lavender,
                font: active ? "AvenirNext-DemiBold" : sans, tracking: 0.5)
            if active {
                let x = tabX[i]
                line(x - 39, barY + 23, x - 7, barY + 23, 0.85, gold, 0.81)
                line(x + 7, barY + 23, x + 39, barY + 23, 0.85, gold, 0.81)
                diamond(x, barY + 23, 3.5)
            }
        }
        let check = CGRect(x: 1073, y: barY - 10, width: 20, height: 20)
        box(check, 5, calm ? 0xAA8ADA : 0x211C39, 0.98)
        box(check, 5, calm ? 0xDCC5FF : lavender, 0.91, stroke: 1.2)
        if calm {
            line(1077, barY, 1081, barY + 4, 2.6, 0x150C2D)
            line(1080.3, barY + 4.4, 1089, barY - 4.6, 2.6, 0x150C2D)
        }
        text("50% calmer", 1106, barY, 19, ivory, left: true)
        text(["1×", "½×", "¼×"][speed], 1289, barY, 19, ivory, tracking: 0.5)
        line(1326, barY - 11, 1326, barY + 11, 1, lavender, 0.35)
        if paused {
            ctx.setFillColor(color(ivory).cgColor)
            ctx.move(to: CGPoint(x: 1357, y: barY - 10))
            ctx.addLine(to: CGPoint(x: 1373, y: barY))
            ctx.addLine(to: CGPoint(x: 1357, y: barY + 10))
            ctx.fillPath()
        } else {
            for x: CGFloat in [1358, 1367] {
                box(CGRect(x: x, y: barY - 8.5, width: 3.8, height: 17), 1, ivory, 1)
            }
        }
        line(56, 110, 1384, 110, 0.8, lavender, 0.22)
    }

    func gallery() {
        for s: CGFloat in [-1, 1] {
            ctx.saveGState()
            ctx.translateBy(x: 720 + s * 1178, y: 446)
            for r: CGFloat in [539, 558, 565, 632] { circle(0, 0, r, 0xB696D1, 0.18, stroke: 0.78) }
            for j in -52...52 {
                let a = CGFloat(j) * 0.0118
                let r: CGFloat = j % 5 == 0 ? 548 : 552
                line(-s * r * cos(a), r * sin(a), -s * 558 * cos(a), 558 * sin(a), 0.8, lavender, 0.23)
            }
            for j in -2...2 {
                let a = CGFloat(j) * 0.244
                let x = -s * 565 * cos(a)
                let y = 565 * sin(a)
                if j == 0 {
                    circle(x, y, 16, 0x11112A)
                    circle(x, y, 13, gold, 0.51, stroke: 0.78)
                    star(x, y, 18, gold, 0.77)
                } else {
                    diamond(x, y, 3.4, gold, 0.72)
                }
            }
            ctx.restoreGState()
        }
        let phrases = ["A soft, rolling wave", "A spiraling pull", "Two quick pulses"]
        for i in 0..<3 {
            let y = centerY[i]
            symbol(266, y, i)
            text(styles[i], 348, y - 14, 45, ivory, font: titleFont, tracking: 0.24, left: true)
            text(phrases[i], 349, y + 29, 18, 0xBCBAD1, left: true)
            if i < 2 {
                let mid = y + 107.5
                line(224, mid, 1220, mid, 0.72, lavender, 0.16)
            }
        }
        let frame = CGRect(x: 600, y: footerY - 26, width: 240, height: 52)
        box(frame, 10.4, 0x17162E, 0.92)
        box(frame, 10.4, 0xB7A6DB, 0.46, stroke: 1)
        text("Ripple all", 688, footerY, 18, ivory)
        box(CGRect(x: 752, y: footerY - 13.5, width: 66, height: 27), 6, lavender, 0.35, stroke: 1)
        text("Space", 785, footerY, 14, 0xD6D4EC)
    }
}
