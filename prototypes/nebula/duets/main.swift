import AppKit
import MetalKit

do {
  let renderer = try Renderer()
  if args.count > 2 && args[1] == "--proof" {
    try proofs(renderer, args[2])
  } else if args.dropFirst().first == "--check" {
    check(renderer)
  } else if args.dropFirst().first == "--frames" {
    reel(renderer, false)
  } else if args.dropFirst().first == "--stacks" {
    reel(renderer, true)
  } else {
    preview(renderer)
  }
} catch {
  fputs(error.localizedDescription + "\n", stderr)
  exit(1)
}
