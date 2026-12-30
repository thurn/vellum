"""The source findings that `just set check --mark` reports: what the `source` checks would refuse
in the files this change touches, so that a card's author learns of it before landing.
"""

from __future__ import annotations

from collections.abc import Iterable
from pathlib import Path

from . import citations, file_length, git_changes, paths, rule_ownership


def _too_long(root: Path, changed_paths: Iterable[str]) -> list[str]:
    sources = [
        rel
        for rel in changed_paths
        if Path(rel).suffix in file_length.SUFFIXES and (root / rel).is_file()
    ]
    if not (
        sources
        and (found := file_length.check(root, file_length.ALLOWLIST, only=sources))
    ):
        return []
    header = "`source:file-length` will refuse the landing. Split each file:"
    return ["", header, *(f"  {line}" for line in found)]


def long_files(base: str) -> list[str]:
    """The file-length findings alone, which cost little enough to report before the build.
    Empty when git fails: `problems` reports that."""
    try:
        changed_paths = git_changes.changed_paths(paths.REPO, base)
    except git_changes.GitFailed:
        return []
    return _too_long(paths.REPO, changed_paths)


def problems(base: str) -> list[str]:
    """Report source findings relevant to changes since `base`, including uncommitted edits."""
    root = paths.REPO
    try:
        changed_paths = git_changes.changed_paths(root, base)
    except git_changes.GitFailed as error:
        return ["", f"Source checks could not run: {error}"]
    rust = [
        rel for rel in changed_paths if rel.endswith(".rs") and (root / rel).is_file()
    ]
    out = _too_long(root, changed_paths)
    cited = [rel for rel in rust if citations.cites(rel)]
    ownership = rule_ownership.inputs_changed(changed_paths)
    if not (cited or ownership):
        return out
    rules, missing = citations.step_rules(citations.pinned(root), fetch=True)
    if rules is None:
        return [*out, "", f"Rules source checks could not run: {missing}"]
    if cited and (wrong := citations.check(root, rules, cited)):
        out += [
            "",
            "`source:citations` will refuse the landing. Correct each citation so that its "
            "number, link and quotation match the pinned rules (`engine/AGENTS.md`):",
        ]
        out += [f"  {line}" for line in wrong]
    if ownership and (wrong := rule_ownership.check(root, rules)):
        out += ["", "`source:rule-ownership` will refuse the landing:"]
        out += [f"  {line}" for line in wrong]
    return out
