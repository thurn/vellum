"""The source findings that `just set check --mark` reports: what the `source` checks would refuse
in the Rust files this change touches, so that a card's author learns of it before landing.
"""

from __future__ import annotations

from . import citations, file_length, git_changes, paths, rule_ownership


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
    out: list[str] = []
    if rust and (long := file_length.check(root, file_length.ALLOWLIST, only=rust)):
        out += ["", "`source:file-length` will refuse the landing. Split each file:"]
        out += [f"  {line}" for line in long]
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
