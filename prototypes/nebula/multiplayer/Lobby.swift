import AppKit

extension Artwork {
    func lobby() {
        let center: CGFloat = 1025
        let frame = CGRect(x: 701, y: 59, width: 648, height: 782)
        let moon: CGFloat = 417.6
        emblem(moon, 320, 31)
        text("VELLUM", moon, 389, 54, ivory, font: titleFont, tracking: 10, shadow: true)
        line(moon - 103, 438, moon - 10, 438, 1, ivory, 0.73)
        line(moon + 10, 438, moon + 103, 438, 1, ivory, 0.73)
        diamond(moon, 438, 4, ivory)
        ctx.saveGState()
        ctx.setShadow(offset: CGSize(width: 0, height: -8), blur: 42, color: color(0x04020D, 0.78).cgColor)
        box(frame, 35, 0x100E23, 0.93)
        ctx.restoreGState()
        ctx.saveGState()
        ctx.addPath(CGPath(roundedRect: frame, cornerWidth: 35, cornerHeight: 35, transform: nil))
        ctx.clip()
        let colors = [
            color(0x372555, 0.76).cgColor, color(0x141027, 0.54).cgColor, color(0x111020, 0.74).cgColor,
        ]
        let grad = CGGradient(colorsSpace: colorSpace, colors: colors as CFArray, locations: [0, 0.6, 1])!
        ctx.drawRadialGradient(
            grad, startCenter: CGPoint(x: center - 36, y: 155), startRadius: 0,
            endCenter: CGPoint(x: center, y: 230), endRadius: 652, options: [.drawsAfterEndLocation])
        for i in 0..<420 {
            let x = CGFloat((i * 73 + 7) % 647)
            let y = CGFloat((i * i * 11 + i * 9 + 5) % 773)
            circle(
                frame.minX + x, frame.minY + y, 0.32 + CGFloat(i % 9) * 0.105, 0xE8DAFF,
                0.07 + 0.035 * CGFloat(i % 8))
        }
        for d: CGFloat in [-1, 1] {
            let x = center + d * 510
            for radius: CGFloat in [214, 222, 229] { circle(x, 450, radius, 0xD4B4EF, 0.17, stroke: 0.78) }
            for j in -25...25 {
                let a = CGFloat(j) * 0.037
                let u: CGFloat = j % 5 == 0 ? 214 : 218
                line(
                    x - d * 222 * cos(a), 450 + 222 * sin(a), x - d * u * cos(a), 450 + u * sin(a), 0.9, gold,
                    0.25)
            }
            star(center + d * 288, 450, 8.5, gold, 0.69)
        }
        ctx.restoreGState()
        box(frame, 35, gold, 0.86, stroke: 1.45)
        box(frame.insetBy(dx: 7, dy: 7), 29, 0xE1BBF4, 0.4, stroke: 0.88)
        for y: CGFloat in [66, 834] {
            diamond(center, y, 7, 0x190F29)
            diamond(center, y, 4, gold)
        }
        circle(1291, 116, 20, 0x0A061F, 0.64)
        circle(1291, 116, 20, gold, 0.55, stroke: 1.1)
        ctx.setLineCap(.round)
        line(1284, 109, 1298, 123, 2, ivory)
        line(1298, 109, 1284, 123, 2, ivory)
        text("Multiplayer", center, 151, 55, ivory, font: titleFont, tracking: 0.9, shadow: true)
        for sign: CGFloat in [-1, 1] {
            line(center + sign * 20, 211, center + sign * 219, 211, 1, gold, 0.55)
            diamond(center + sign * 225, 211, 3, gold, 0.72)
            line(center + sign * 12, 653, center + sign * 239, 653, 0.94, lavender, 0.32)
        }
        star(center, 211, 15, ivory)
        diamond(center, 653, 4.2, gold)
        text("Have an invite?", center, 397, 29, 0xE1CFEC, font: "Baskerville-SemiBold", tracking: 0.36)
        let entry = CGRect(x: 772, y: 443, width: 506, height: 65)
        box(entry, 13, 0x0A081A, 0.83)
        box(entry, 13, 0xBEA7DC, 0.77, stroke: 1.3)
        ctx.saveGState()
        ctx.translateBy(x: 807, y: 475.5)
        ctx.rotate(by: -CGFloat.pi / 4)
        for x: CGFloat in [-19, 2] {
            box(CGRect(x: x, y: -6.4, width: 17, height: 12.8), 6.4, 0xDECEF9, 1, stroke: 2.9)
        }
        line(-7, 0, 7, 0, 2.9, 0xDECEF9)
        ctx.restoreGState()
        text("Invite link or code", 842, 475.5, 21, 0xABA3BE, left: true)
        let join = CGRect(x: 772, y: 537, width: 506, height: 64)
        box(join, 13, 0x242137, 0.92)
        box(join, 13, lavender, 0.27, stroke: 1.3)
        text("Join game", center, 567, 28, 0x9993AC, font: "Baskerville-SemiBold")
        let rejoin = CGRect(x: 814, y: 703, width: 422, height: 68)
        box(rejoin, 13.6, 0x241B3D, 0.92)
        box(rejoin, 13.6, gold, 0.65, stroke: 1.2)
        text("Rejoin cygnus", center, 735, 30, ivory, font: "Baskerville-SemiBold", tracking: 0.3)
    }
}

extension Artwork {
    // The original screenshots stay local. A fresh checkout uses the same host
    // bounds so that both the overlay and its press coordinates still line up.
    func referencePanel(_ mode: Mode) {
        let desktop = mode == .desktop
        let cx = CGFloat(mode.host.x)
        let w = CGFloat(mode.host.z)
        let h = CGFloat(mode.host.w)
        let panel = desktop
            ? CGRect(x: 1102, y: 238, width: 1253, height: 1756)
            : CGRect(x: 62, y: 62, width: 1180, height: 1653)
        let screen = CGRect(x: 0, y: 0, width: Int(mode.pixelSize.x), height: Int(mode.pixelSize.y))
        box(screen, 0, 0x292B37, 1)
        box(panel, 0.36 * h, 0x202531, 1)
        box(panel, 0.36 * h, 0x8894AE, 0.9, stroke: 3)
        let title = desktop ? CGFloat(362) : 230
        text("MULTIPLAYER", cx, title, desktop ? 94 : 82, ivory, font: titleFont)
        let divider = desktop ? CGFloat(478) : 359
        line(cx - 0.49 * w, divider, cx + 0.49 * w, divider, 2, lavender, 0.5)
        star(cx, divider, 19, ivory)
        func row(_ label: String, _ y: CGFloat, _ height: CGFloat, _ fill: Int, _ ink: Int, _ length: CGFloat) {
            let frame = CGRect(x: cx - length / 2, y: y - height / 2, width: length, height: height)
            box(frame, height * 0.2, fill, 1)
            box(frame, height * 0.2, 0x9996BA, 0.66, stroke: 2)
            text(label, cx, y, height * 0.4, ink, font: "Baskerville-SemiBold")
        }
        row("Host game", CGFloat(mode.host.y), h, 0x492E80, ivory, w)
        text("Have an invite?", cx, desktop ? 678 : 775, desktop ? 36 : 46, 0xD8C3FF, font: titleFont)
        row("Invite link or code", desktop ? 778 : 924, desktop ? h : 116, 0x151927, lavender, w)
        row("Join game", desktop ? 896 : 1080, desktop ? h : 116, 0x222838, 0x8A93AB, w)
        row("Rejoin cygnus", desktop ? 1015 : 1470, desktop ? h : 127, 0x161A28, ivory, desktop ? w : 747)
    }
}
