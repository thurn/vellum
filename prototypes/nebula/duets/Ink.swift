import AppKit
import Metal

let gold = 0xE5C796
let ivory = 0xFFF3DF
let lavender = 0xAAABC4
let titleFont = "Baskerville"
let sans = "AvenirNext-Medium"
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

}
