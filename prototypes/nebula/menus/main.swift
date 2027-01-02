import AppKit
import MetalKit

do {
  let renderer = try Renderer()
  if args.count > 2 && args[1] == "--proof" {
    try proofs(renderer, args[2])
  } else if args.contains("--check") {
    check(renderer)
  } else if args.contains("--frames") {
    reel(renderer)
  } else {
    preview(renderer)
  }
} catch {
  fputs(error.localizedDescription + "\n", stderr)
  exit(1)
}
