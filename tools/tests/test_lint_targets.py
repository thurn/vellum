"""Which targets of the workspace's packages the Clippy builds check."""

from __future__ import annotations

import tomllib

from vellum_tools import paths, workspace


def test_a_target_without_tests_is_not_linted_as_a_bench() -> None:
    """`--all-targets` checks a library or binary again under `cfg(test)` while its `bench` is on,
    even with `test = false`. Every card crate was linted twice that way."""
    manifests = [
        path
        for side in ("engine/crates", "client/crates")
        for path in sorted((paths.REPO / side).glob("*/Cargo.toml"))
    ]
    manifests.extend(
        paths.REPO / "engine/cards" / name / "Cargo.toml"
        for name in sorted(workspace.local_packages(paths.REPO))
        if name.startswith("cards_")
    )
    twice = []
    for path in manifests:
        manifest = tomllib.loads(path.read_text(encoding="utf-8"))
        targets = [manifest.get("lib", {}), *manifest.get("bin", [])]
        if any(t.get("test") is False and t.get("bench", True) for t in targets):
            twice.append(path.relative_to(paths.REPO).as_posix())
    assert not twice, f"add `bench = false` beside `test = false` in {twice}"
