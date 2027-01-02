import AppKit
import MetalKit

do {
    let renderer = try Renderer()
    if args.count > 2 && args[1] == "--proof" {
        for i in 0..<6 {
            var s = PairState()
            s.page = min(2, i)
            if i == 5 { s.page = 3 }
            if i == 3 {
                s.page = 0
                s.original = false
            }
            if i == 4 {
                s.page = 0
                s.replay(false)
                s.tick(0.178)
            }
            let t = renderer.target(2880, 1800)
            renderer.draw(t, s)
            try png(t, args[2] + "/proof" + String(i) + ".png")
        }
    } else if args.dropFirst().first == "--check" {
        check(renderer)
    } else if args.dropFirst().first == "--frames" {
        reel(renderer, false)
    } else if args.dropFirst().first == "--loop" {
        reel(renderer, true)
    } else {
        preview(renderer)
    }
} catch {
    fputs(error.localizedDescription + "\n", stderr)
    exit(1)
}
