"""Ignite's source-rule and repository checks: the `commit`, `source`, `markdown` and
`repository` families of `ignite/checks/rules.toml`, and its families of Phase drafts,
`phase-drafts-borrowed` and `phase-drafts-compile`.

Two commands, both run from the checkout's root:

- `list <family>` prints one JSON line per check of the family:
  `{"check": "source:file-length", "inputs": ["engine/crates/**", ...]}`. `inputs` are the
  paths and patterns that check reads beyond the family's own `inputs`. The commit check adds
  a `digest` of the commit subjects since `IGNITE_BASE`, which it reads and no tree ID
  covers, so Ignite reuses its pass only for the same subjects.
- `run <family> <check>...` runs the checks named, with or without the family prefix, and
  writes one JSON line per check to the file named by `IGNITE_RESULTS` (to standard output
  when it is unset): `{"check": ..., "outcome": "pass" | "fail" | "incomplete", "at": ...,
  "message": ...}`. It exits 1 when a check failed and 2 for a check it does not know.

`source:new-findings` runs the file-local checks of `source` again and fails on what the base
commit does not have (`new_findings.py` says why).

A check reports `incomplete`, never a pass, when it cannot run: the Comprehensive Rules text
is neither in the machine's cache nor downloadable, the Scryfall rulings are neither cached
nor downloadable, `just` is older than the justfile's format needs, or git cannot answer.
Only the checks that read the rules or the rulings download anything, and only when their
cache file is missing.

Each check wraps the function that implements it in a domain module (`file_length.check`,
`two_player.check`, ...), so the rule lives in one place.
"""

from __future__ import annotations

import argparse
import json
import os
import sys
from collections.abc import (
    Callable,
    Sequence,
)
from dataclasses import dataclass
from pathlib import Path

from .. import (
    banned,
    bounded_quantity,
    bug_history,
    card_leaves,
    card_names,
    choice_position,
    citations,
    discarded_push,
    draft_scope,
    file_length,
    function_length,
    ignite_safety,
    literals,
    module_idle,
    paths,
    plan_references,
    rule_ownership,
    rulings,
    thread_starts,
    two_player,
)
from . import new_findings
from .rule_checks import (
    CARD_NAME_MODULES,
    LOCATION,
    QUOTED,
    RULES_VERSION,
    SCENARIO_FIXTURE_INPUTS,
    TEXT_SUFFIXES,
    allowlist,
    board_door_check,
    borrowed_drafts_check,
    card_names_check,
    check_inputs_check,
    citations_code,
    citations_docs,
    commit_digest,
    commit_subject,
    conflict_markers,
    conventions_check,
    discarded_push_check,
    divergences,
    draft_compile_check,
    file_length_check,
    function_length_check,
    justfile_format_check,
    literals_check,
    markdown_conflict_markers,
    module,
    module_idle_check,
    phase_drafts_check,
    plan_references_check,
    rule_ownership_check,
    rulings_check,
    scenario_fixtures_check,
    scenario_guards_check,
    test_modules_check,
    two_player_check,
)
from .rule_files import (
    SELF,
    SOURCE_MANIFEST,  # noqa: F401  (tests read it here)
    Incomplete,
    RuleFiles,
    git,  # noqa: F401  (tests run git through it)
)

# The files that are scanned for conflict markers, by suffix.


@dataclass(frozen=True)
class Check:
    name: str
    family: str
    run: Callable[[RuleFiles], list[str]]
    # What the check reads beyond the family's own inputs.
    inputs: tuple[str, ...]
    # File-local checks use globs for the files they scan and literal paths for shared inputs.
    file_local: bool = False

    @property
    def full(self) -> str:
        return f"{self.family}:{self.name}"


def whole(
    name: str, family: str, run: Callable[[Path], list[str]], inputs: tuple[str, ...]
) -> Check:
    return Check(name, family, lambda files: run(files.root), inputs)


def tree(directories: Sequence[str]) -> list[str]:
    return [f"{d}/**" for d in directories]


# What a check reads that no file holds, by check name (see `commit_digest`).
DIGESTS: dict[str, Callable[[Path], str]] = {
    "commit-subject": commit_digest,
    "new-findings": new_findings.digest,
}


MARKDOWN = ["*.md", "**/*.md"]
CITING: tuple[str, ...] = citations.ROOTS
CITED_CODE: list[str] = [
    *tree([r for r in CITING if r != "docs"]),
    *[
        f"docs/{star}*{ext}"
        for ext in sorted(citations.EXTENSIONS - {".md"})
        for star in ("", "**/")
    ],
]
CITED_DOCS: list[str] = [f"{r}/**/*.md" for r in CITING]
RULES_TREE: list[str] = tree(two_player.RULES)
SCANNED_TREE: list[str] = [*tree(two_player.ALSO_SCANNED), *RULES_TREE]


CARD_NAME_TREE: list[str] = tree(card_names.SCOPE)

CARD_NAME_INPUTS: list[str] = [
    *CARD_NAME_TREE,
    "engine/crates/**",
    "data/card-store.tsv",
    allowlist("card-names"),
    *CARD_NAME_MODULES,
]

PHASE_DRAFT_INPUTS: tuple[str, ...] = (
    f"{draft_scope.CARDS}/**",
    draft_scope.STORE,
    *(p + "**" if p.endswith("/") else p for p in draft_scope.SHARED),
)


CHECKS: tuple[Check, ...] = (
    whole("commit-subject", "commit", commit_subject, ()),
    Check(
        "conflict-markers",
        "source",
        conflict_markers,
        tuple(f"**/*{s}" for s in TEXT_SUFFIXES if s != ".md"),
        file_local=True,
    ),
    Check(
        "file-length",
        "source",
        file_length_check,
        (
            *tree(file_length.SCOPE),
            allowlist("file-length"),
            module("file_length"),
        ),
        file_local=True,
    ),
    Check(
        "function-length",
        "source",
        function_length_check,
        (
            *tree(function_length.SCOPE),
            allowlist("function-length"),
            module("function_length"),
            module("rust_items"),
            module("card_names_lex"),
        ),
        file_local=True,
    ),
    Check(
        "literals",
        "source",
        literals_check,
        (
            *tree(literals.SCOPE),
            allowlist("literals"),
            module("literals"),
            module("card_names"),
        ),
        file_local=True,
    ),
    whole(
        "thread-starts",
        "source",
        thread_starts.check,
        (
            *[f"{crate}/src/**" for crate in thread_starts.CRATES],
            allowlist("thread-starts"),
            module("thread_starts"),
        ),
    ),
    Check(
        "check-inputs",
        "source",
        check_inputs_check,
        # The check reads the test code of the Rust files under engine/, client/ and ignite/,
        # and the tracked paths that its literals might name, which are anywhere in the repository.
        (
            "engine/**",
            "client/**",
            "ignite/crates/**",
            "data/**",
            "docs/sample-decks/**",
            "docs/incidents/**",
            module("check_inputs"),
        ),
        file_local=True,
    ),
    whole(
        "banned",
        "source",
        banned.check,
        (
            *tree(banned.DIRECTORIES),
            banned.POLICY,
            module("banned"),
        ),
    ),
    Check(
        "card-names",
        "source",
        card_names_check,
        tuple(CARD_NAME_INPUTS),
        file_local=True,
    ),
    Check(
        "scenario-fixtures",
        "source",
        scenario_fixtures_check,
        ("**/*.rs", *SCENARIO_FIXTURE_INPUTS),
        file_local=True,
    ),
    Check(
        "scenario-guards",
        "source",
        scenario_guards_check,
        ("engine/cards/**", module("scenario_guards")),
        file_local=True,
    ),
    whole(
        "module-idle",
        "source",
        module_idle_check,
        (*module_idle.INPUTS, module("module_idle")),
    ),
    Check(
        "test-modules",
        "source",
        test_modules_check,
        ("engine/crates/**", module("test_modules"), module("card_names_lex")),
        file_local=True,
    ),
    Check(
        "two-player",
        "source",
        two_player_check,
        (*SCANNED_TREE, module("two_player")),
        file_local=True,
    ),
    Check(
        "board-door",
        "source",
        board_door_check,
        (*RULES_TREE, module("board_door"), module("two_player")),
        file_local=True,
    ),
    whole(
        "bounded-quantity",
        "source",
        lambda root: bounded_quantity.check(root),
        (*tree(bounded_quantity.SCANNED), module("bounded_quantity")),
    ),
    whole(
        "choice-position",
        "source",
        lambda root: choice_position.check(root),
        (*tree(choice_position.SCANNED), module("choice_position")),
    ),
    whole(
        "card-leaves",
        "source",
        lambda root: card_leaves.check(root),
        (
            "engine/crates/*/Cargo.toml",
            "engine/crates/*/src/**",
            "client/crates/*/Cargo.toml",
            "client/crates/*/src/**",
            allowlist("card-leaves"),
            module("card_leaves"),
        ),
    ),
    Check(
        "discarded-push",
        "source",
        discarded_push_check,
        (*tree(discarded_push.SCANNED), module("discarded_push"), module("two_player")),
        file_local=True,
    ),
    Check(
        "plan-references",
        "source",
        plan_references_check,
        (*tree(plan_references.SCANNED), module("plan_references")),
        file_local=True,
    ),
    whole(
        "ignite-safety",
        "source",
        lambda root: ignite_safety.check(root),
        (*ignite_safety.INPUTS, module("ignite_safety")),
    ),
    Check(
        "citations",
        "source",
        citations_code,
        (*CITED_CODE, RULES_VERSION, module("citations")),
        file_local=True,
    ),
    whole(
        "rule-ownership",
        "source",
        rule_ownership_check,
        tuple(tree(rule_ownership.SOURCE_ROOTS) + list(rule_ownership.INPUT_FILES)),
    ),
    whole(
        "divergences",
        "source",
        divergences,
        (
            "data/oracle-divergences.json",
            "data/oracle-unconfirmed.json",
            RULES_VERSION,
            module("card_diverge"),
            module("oracle_lists"),
            module("citations"),
        ),
    ),
    whole(
        "rulings",
        "source",
        rulings_check,
        (
            "data/rulings-ledger.json",
            "data/rulings-groups.json",
            "data/rulings-two-player.json",
            rulings.JUDGE_QUESTIONS,
            rulings.RULES_EXAMPLES,
            rulings.XMAGE_TESTS + "/*.json",
            RULES_VERSION,
            module("citations"),
            "data/card-store.tsv",
            "engine/cards/**",
            "engine/crates/vellum_cards/src/library/**",
            "data/set-groups.json",
            "data/supplements.json",
            "engine/crates/vellum_card/src/**",
            "engine/crates/vellum_card_text/src/**",
            module("rulings"),
            module("xmage_tests"),
            module("xmage_pin"),
            module("oracles"),
            module("xmage_java_tokens"),
            module("xmage_test_parse"),
            module("xmage_test_calls"),
            module("xmage_test_checks"),
            module("xmage_test_values"),
            module("xmage_test_format"),
        ),
    ),
    whole(
        "phase-drafts",
        "source",
        phase_drafts_check,
        PHASE_DRAFT_INPUTS,
    ),
    whole(
        "borrowed-drafts",
        "phase-drafts-borrowed",
        borrowed_drafts_check,
        PHASE_DRAFT_INPUTS,
    ),
    whole(
        "draft-literals",
        "phase-drafts-compile",
        draft_compile_check,
        (*PHASE_DRAFT_INPUTS, "engine/crates/**"),
    ),
    Check(
        "markdown-conflict-markers",
        "markdown",
        markdown_conflict_markers,
        tuple(MARKDOWN),
    ),
    whole(
        "bug-history",
        "markdown",
        bug_history.check,
        (bug_history.HISTORY, module("bug_history")),
    ),
    whole(
        "citations-docs",
        "markdown",
        citations_docs,
        (*CITED_DOCS, RULES_VERSION, module("citations")),
    ),
    whole(
        "justfile-format",
        "repository",
        justfile_format_check,
        ("justfile", module("justfile_format")),
    ),
    whole(
        "conventions",
        "repository",
        conventions_check,
        (
            "data/ui-conventions.json",
            "data/ui-timing.json",
            "data/arena-motion.json",
            "docs/ui-conventions.md",
            module("conventions"),
        ),
    ),
)


FILE_LOCAL: tuple[Check, ...] = tuple(c for c in CHECKS if c.file_local)


def new_findings_check(files: RuleFiles) -> list[str]:
    return new_findings.check(
        files, [(c.name, lambda f, c=c: found_by(c, f)) for c in FILE_LOCAL]
    )


CHECKS += (
    Check(
        "new-findings",
        "source",
        new_findings_check,
        tuple(dict.fromkeys(p for c in FILE_LOCAL for p in c.inputs)),
        file_local=True,
    ),
)


def found_by(check: Check, files: RuleFiles) -> list[str]:
    """What the check finds in `files`, run once for each tree of a batch."""
    if check.name not in files.found:
        files.found[check.name] = check.run(files)
    return files.found[check.name]


def family_checks(family: str) -> list[Check]:
    return [c for c in CHECKS if c.family == family]


def listing(family: str, root: Path) -> list[dict[str, str | list[str]]]:
    # Ignite keys partial listings separately from the inventory used at the tip. Use Git
    # for the actual diff, including paths the launcher cannot pass as live files.
    files = RuleFiles(root)
    changed = None
    if family == "source" and "IGNITE_GATE_PATHS" in os.environ:
        changed = files.landing()
    lines: list[dict[str, str | list[str]]] = []
    for c in family_checks(family):
        inputs: Sequence[str] = c.inputs
        if changed is not None:
            touched = files.touched(changed, inputs)
            if not touched:
                continue
            if c.file_local:
                shared = tuple(p for p in inputs if "*" not in p)
                if not set(shared).intersection(touched):
                    live = [p for p in touched if files.is_file(p)]
                    inputs = [*shared, *live]
        line: dict[str, str | list[str]] = {
            "check": c.full,
            "inputs": [SELF, *files.matching(inputs)],
        }
        if c.name in DIGESTS:
            line["digest"] = DIGESTS[c.name](root)
        lines.append(line)
    return lines


def result(check: Check, files: Path | RuleFiles) -> dict[str, object]:
    """One check's result line."""
    try:
        found = found_by(check, RuleFiles(files) if isinstance(files, Path) else files)
    except Incomplete as reason:
        return {"check": check.full, "outcome": "incomplete", "message": str(reason)}
    if not found:
        return {"check": check.full, "outcome": "pass"}
    quoted = found[:QUOTED]
    if len(found) > QUOTED:
        quoted.append(f"(+{len(found) - QUOTED} more)")
    line: dict[str, object] = {
        "check": check.full,
        "outcome": "fail",
        "message": "\n".join(quoted),
    }
    where = LOCATION.match(found[0])
    if where:
        line["at"] = where.group(1)
    return line


def find(family: str, names: Sequence[str]) -> list[Check]:
    known = {c.name: c for c in family_checks(family)}
    chosen = []
    for name in names:
        short = name.removeprefix(f"{family}:")
        if short not in known:
            raise KeyError(name)
        chosen.append(known[short])
    return chosen


def main(argv: Sequence[str]) -> int:
    parser = argparse.ArgumentParser(prog="vellum_tools.ignite.rules")
    sub = parser.add_subparsers(dest="verb", required=True)
    for verb in ("list", "run"):
        p = sub.add_parser(verb)
        p.add_argument("family", choices=sorted({c.family for c in CHECKS}))
        if verb == "run":
            p.add_argument("checks", nargs="+")
    args = parser.parse_args(argv)
    if args.verb == "list":
        for entry in listing(args.family, paths.REPO):
            print(json.dumps(entry))
        return 0
    try:
        chosen = find(args.family, args.checks)
    except KeyError as unknown:
        print(f"no check named {unknown.args[0]} in {args.family}", file=sys.stderr)
        return 2
    files = RuleFiles(paths.REPO)
    lines = [result(check, files) for check in chosen]
    text = "".join(json.dumps(line) + "\n" for line in lines)
    target = os.environ.get("IGNITE_RESULTS")
    if target:
        with open(target, "a", encoding="utf-8") as results:
            results.write(text)
    else:
        sys.stdout.write(text)
    return 1 if any(line["outcome"] == "fail" for line in lines) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
