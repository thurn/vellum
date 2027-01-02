import AppKit
import MetalKit

func still(_ r: Renderer, _ name: String, _ mode: Mode, _ style: Int, _ time: Float, _ age: Float) throws {
    var s = PreviewState()
    s.mode = mode
    s.calm = !args.contains("--full")
    s.style = max(0, style)
    s.original = style < 0
    s.time = time
    let w = Int(mode.pixelSize.x) * (mode == .compare ? 3 : 1)
    let h = Int(mode.pixels.y)
    s.size = [Float(w), Float(h)]
    if age >= 0 {
        s.time -= age
        s.together()
        s.time = time
    }
    let dest = r.target(w, h)
    r.draw(dest, s)
    try png(dest, name)
}
do {
    let r = try Renderer()
    switch args.dropFirst().first {
    case "--still":
        try still(r, args[2], Mode(rawValue: Int(args[3])!)!, Int(args[4])!, Float(args[5])!, Float(args[6])!)
    case "--proof":
        for mode in Mode.allCases {
            try still(r, args[2] + "/sample" + String(mode.rawValue) + ".png", mode, mode.rawValue % 3, 1.5, -1)
        }
    case "--intensity": intensityComparison(r)
    case "--movie": movie(r, loop: false)
    case "--loop": movie(r, loop: true)
    case "--check": validate(r)
    default: preview(r)
    }
} catch {
    fputs(error.localizedDescription + "\n", stderr)
    exit(1)
}
