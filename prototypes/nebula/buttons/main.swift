import AppKit
import MetalKit

do {
    let renderer = try Renderer()
    switch args.dropFirst().first {
    case "--still":
        precondition(args.count >= 7, "--still image.png page style time pressAge")
        var state = VisualState()
        state.calm = !args.contains("--full")
        state.mode = Int(args[3])!
        state.style = Int(args[4])!
        state.time = Float(args[5])!
        let age = Float(args[6])!
        if age >= 0 { for i in state.visible { state.fire(i, 0.95, 0.08, state.time - age) } }
        let surface = renderer.target(2880, 1800)
        renderer.draw(surface, state)
        try png(surface, args[2])
    case "--icon": try icon(renderer, args[2])
    case "--frames": reel(renderer, Int(args[2])!, Int(args[3])!)
    case "--check": try check(renderer)
    default: runApp(renderer)
    }
} catch {
    fputs(error.localizedDescription + "\n", stderr)
    exit(1)
}
