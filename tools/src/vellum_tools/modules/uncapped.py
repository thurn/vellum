#!/usr/bin/env python3
"""Cargo's `RUSTC_WRAPPER` for linting a module: compile module crates without the lint cap.

The engine's shared Clippy build caps every lint at a warning. Under the cap a crate's `forbid`
is only a warning, so `#[allow]` in a module could silence a lint that `modules/clippy.toml`
requires. Cargo hashes the cap into every unit but does not hash this wrapper, so removing the
cap here keeps the engine units that Clippy already checked and still enforces the module's lints.
"""

import os
import sys

# The packages (space-separated) to compile without the cap, and the wrapper that was already configured, if any.
PACKAGE = "VELLUM_UNCAPPED_PACKAGE"
NEXT = "VELLUM_UNCAPPED_NEXT"
CAP = "--cap-lints=warn"


def command(args: list[str], env: dict[str, str]) -> list[str]:
    """The command to run for a compile that Cargo asked for with `args`."""
    name = env.get("CARGO_PKG_NAME")
    if name in env[PACKAGE].split():
        if CAP not in args:
            raise SystemExit(
                f"{name}: expected {CAP} in the shared Clippy flags"
            )
        args = [arg for arg in args if arg != CAP]
    following = env.get(NEXT)
    return [following, *args] if following else args


if __name__ == "__main__":
    compiler: list[str] = command(sys.argv[1:], dict(os.environ))
    os.execvp(compiler[0], compiler)
