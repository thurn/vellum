"""Ignite's source-rule and repository checks: the `commit`, `source`, `markdown` and
`repository` families of `ignite/checks/rules.toml`, and its two families of Phase drafts,
`phase-drafts-borrowed` and `phase-drafts-daily`.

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
import hashlib
import json
import os
import re
import subprocess
import sys
import uuid
from collections.abc import Callable, Sequence
from dataclasses import dataclass
from pathlib import Path

from .. import (
    banned,
    board_door,
    bounded_quantity,
    bug_history,
    card_diverge,
    card_leaves,
    card_names,
    check_inputs,
    choice_position,
    citations,
    conventions,
    discarded_push,
    draft_scope,
    file_length,
    ignite_safety,
    justfile_format,
    literals,
    module_idle,
    oracle_lists,
    paths,
    plan_references,
    rule_ownership,
    rulings,
    scenario_fixtures,
    scenario_guards,
    scryfall,
    test_modules,
    thread_starts,
    two_player,
)
from .rule_files import Incomplete, RuleFiles, SELF, SOURCE_MANIFEST, git
from .rule_files import landing_changes as landing_changes

RULES_VERSION = "data/rules-version.json"
COMMIT: re.Pattern[str] = re.compile(
    r"^(feat|fix|perf|refactor|test|docs|build|ci|chore|style|revert)"
    r"(\([a-z0-9-]+\))?!?: \S"
)
COMMIT_MAX = 60
# The files that are scanned for conflict markers, by suffix.
TEXT_SUFFIXES = (".py", ".rs", ".md", ".toml", ".json", ".ts", ".tsx", ".css", ".html")
FORMER_LINE: re.Pattern[str] = re.compile(r"^// Phase draft ", re.M)
MARKER: re.Pattern[str] = re.compile(r"^(<{7}|>{7}|={7})( |$)")
# How many problem lines a result quotes.
QUOTED = 20
LOCATION: re.Pattern[str] = re.compile(r"^(\S+?:\d+)(?::|\s|$)")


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


def module(name: str) -> str:
    return f"tools/src/vellum_tools/{name}.py"


def tree(directories: Sequence[str]) -> list[str]:
    return [f"{d}/**" for d in directories]


def markdown_files(files: RuleFiles) -> list[str]:
    """Every Markdown file but the agent skills' (whose YAML front matter mdformat would
    rewrite)."""
    return [
        p
        for p in files.tracked
        if p.endswith(".md") and not p.startswith(".agents/") and files.is_file(p)
    ]


def subject_problems(rows: Sequence[tuple[str, str]]) -> list[str]:
    """What is wrong with commit subjects, given as (short hash, subject)."""
    found = []
    for sha, subject in rows:
        if not COMMIT.match(subject):
            found.append(f"{sha} {subject!r}: not a Conventional Commit (`fix: ...`)")
        elif len(subject) > COMMIT_MAX:
            found.append(f"{sha} {subject!r}: over {COMMIT_MAX} characters")
    return found


def commit_subject(root: Path) -> list[str]:
    """The subjects of the commits since `IGNITE_BASE`, where the branch left `staging`."""
    base = os.environ.get("IGNITE_BASE")
    if not base:
        raise Incomplete("IGNITE_BASE names no commit to count from")
    log = git(root, "log", "--no-merges", "--format=%h%x09%s", f"{base}..HEAD")
    rows = [tuple(row.split("\t", 1)) for row in log.splitlines() if "\t" in row]
    return subject_problems([(sha, subject) for sha, subject in rows])


def commit_digest(root: Path) -> str:
    """A hash of what `commit_subject` reads: the subjects since `IGNITE_BASE`. Without a base,
    or when git cannot answer, a digest no other listing shares, so no pass is reused.
    """
    base = os.environ.get("IGNITE_BASE")
    try:
        if not base:
            raise Incomplete("no IGNITE_BASE")
        log = git(root, "log", "--no-merges", "--format=%s", f"{base}..HEAD")
    except Incomplete:
        return f"unknown:{uuid.uuid4().hex}"
    return hashlib.sha256(log.encode()).hexdigest()


# What a check reads that no file holds, by check name (see `commit_digest`).
DIGESTS: dict[str, Callable[[Path], str]] = {"commit-subject": commit_digest}


def conflict_markers_in(files: RuleFiles, paths: Sequence[str]) -> list[str]:
    found = []
    for rel in paths:
        if not rel.endswith(TEXT_SUFFIXES) or not files.is_file(rel):
            continue
        path = files.root / rel
        for number, line in enumerate(path.read_text(errors="replace").splitlines(), 1):
            if MARKER.match(line):
                found.append(f"{rel}:{number}: conflict marker")
    return found


def conflict_markers(files: RuleFiles) -> list[str]:
    changed = files.landing()
    paths = files.tracked if changed is None else changed
    return conflict_markers_in(files, [p for p in paths if not p.endswith(".md")])


def markdown_conflict_markers(files: RuleFiles) -> list[str]:
    return conflict_markers_in(files, markdown_files(files))


def justfile_format_check(root: Path) -> list[str]:
    try:
        said = subprocess.run(["just", "--version"], capture_output=True, text=True)
    except OSError as error:
        raise Incomplete(f"just did not run: {error}") from error
    have = justfile_format.version(said.stdout)
    if have is None or have < justfile_format.MINIMUM:
        minimum = ".".join(map(str, justfile_format.MINIMUM))
        raise Incomplete(
            f"just {said.stdout.strip() or 'has no version'} is older than {minimum}: "
            "run `cargo install just --locked`"
        )
    command = ["just", "--fmt", "--check", "--unstable"]
    out = subprocess.run(command, cwd=root, capture_output=True, text=True)
    if out.returncode == 0:
        return []
    lines = [line for line in (out.stdout + out.stderr).splitlines() if line]
    return [f"justfile: {line}" for line in lines] + [
        "justfile: not formatted as `just --fmt` writes it"
    ]


def pinned_rules(root: Path) -> dict[str, str]:
    """The pinned Comprehensive Rules, from the cache, else fetched into it (a fresh machine or
    container has no cache); incomplete when they are neither cached nor fetchable."""
    rules, missing = citations.step_rules(citations.pinned(root), fetch=True)
    if rules is None:
        raise Incomplete(missing)
    return rules


def citations_in(root: Path, markdown: bool) -> list[str]:
    only = [
        rel
        for rel, _ in citations.source_files(root)
        if rel.endswith(".md") == markdown
    ]
    if not only:
        return []
    return citations.check(root, pinned_rules(root), only)


def citations_code(files: RuleFiles) -> list[str]:
    root = files.root
    changed = files.landing(RULES_VERSION, module("citations"))
    if changed is None:
        return citations_in(root, markdown=False)
    only = [p for p in changed if not p.endswith(".md") and citations.cites(p)]
    only = [p for p in only if (root / p).is_file()]
    return citations.check(root, pinned_rules(root), only) if only else []


def discarded_push_check(files: RuleFiles) -> list[str]:
    return discarded_push.check(
        files.root, files.landing(module("discarded_push"), module("two_player"))
    )


def plan_references_check(files: RuleFiles) -> list[str]:
    return plan_references.check(files.root, files.landing(module("plan_references")))


def citations_docs(root: Path) -> list[str]:
    return citations_in(root, markdown=True)


def rule_ownership_check(root: Path) -> list[str]:
    return rule_ownership.check(root, pinned_rules(root))


def divergences(root: Path) -> list[str]:
    try:
        bugs, unconfirmed = (
            oracle_lists.entries(root / "data" / name)
            for name in ("oracle-divergences.json", "oracle-unconfirmed.json")
        )
    except ValueError as error:
        return [str(error)]
    return card_diverge.all_problems(bugs, unconfirmed, pinned_rules(root))


def rulings_check(root: Path) -> list[str]:
    bulk = scryfall.cache_dir() / "rulings.jsonl.gz"
    if not bulk.is_file():
        # A missing file is a fault of the machine (its cache was emptied), never of the
        # change being checked, so the check repairs it instead of refusing the landing.
        try:
            bulk = scryfall.bulk_file("rulings")
        except (OSError, LookupError, ValueError) as error:
            raise Incomplete(
                f"machine fault, not the change's: {bulk} is not cached and downloading "
                f"it failed ({error})"
            ) from error
    try:
        return rulings.audit_tree(root, bulk)
    except rulings.RulesUnavailable as error:
        raise Incomplete(str(error)) from error
    except (ValueError, OSError) as error:
        return [str(error)]


def phase_drafts_check(root: Path) -> list[str]:
    """Every card file `just card ingest` wrote and nobody has read is what the current
    translator and Phase pin draft. It drafts only the files whose inputs changed since the
    tree left `IGNITE_BASE`, and every file without a base or in tip verification
    (`draft_scope.affected`). It leaves the drafts that borrow an ability from a hand-written
    card to `borrowed_drafts_check`, since rendering a card needs a build. It also refuses a
    card file with the former marker line (`former_lines`)."""
    return former_lines(root) or phase_drafts(
        root, os.environ.get("IGNITE_BASE"), "translated"
    )


def former_lines(root: Path) -> list[str]:
    """Each card file that still marks a draft with a `// Phase draft` line. Nothing reads that
    line, so the file would count as audited although nobody has read it."""
    return [
        f"{path.relative_to(root).as_posix()}: write its `// Phase draft <digits>:` line "
        "as `// Provisional (unread <digits>, rulings, ui):`"
        for path in sorted((root / "engine" / "cards").rglob("*.rs"))
        if FORMER_LINE.search(path.read_text(encoding="utf-8"))
    ]


def borrowed_drafts_check(root: Path) -> list[str]:
    """What `phase_drafts_check` holds, for the drafts it leaves."""
    return phase_drafts(root, os.environ.get("IGNITE_BASE"), "borrowed")


def every_phase_draft_check(root: Path) -> list[str]:
    """What the two checks above hold, with every file drafted again whatever changed."""
    return former_lines(root) or phase_drafts(root, None, "all")


def phase_drafts(root: Path, base: str | None, part: str) -> list[str]:
    """The problems of `card_recall.problems`, with how many files it drafted on standard
    error. A tree with no unread draft passes without drafting anything. The cards a draft
    borrows from are rendered by the binary of the `engine-scenario` product, which the families
    that borrow need, and never by a build of the check's own. A machine without the pinned
    Phase JSON or that binary has no verdict."""
    # Imported here: drafting pulls in the translator, which no other check of the family
    # needs on every run.
    from .. import card, card_recall, draft_scope
    from .rust import SCENARIO_PROGRAM

    sources = card.Sources(
        store=root / "data" / "card-store.tsv",
        cards=root / "engine" / "cards",
    )
    try:
        return card_recall.problems(
            sources,
            scope=lambda found: draft_scope.affected(root, base, found),
            say=lambda line: print(f"phase-drafts: {line}", file=sys.stderr),
            part=card_recall.Part(part),
            binary=paths.built_program(root, SCENARIO_PROGRAM),
        )
    except card_recall.Unavailable as reason:
        raise Incomplete(f"machine fault, not the change's: {reason}") from reason


def draft_compile_check(root: Path) -> list[str]:
    """What the translator writes still compiles against the engine's types
    (`draft_compile.problems`). A machine without the pinned Phase JSON has no verdict.
    """
    # Imported here, as `phase_drafts` imports the translator.
    from .. import card_recall, draft_compile

    try:
        return draft_compile.problems(root)
    except card_recall.Unavailable as reason:
        raise Incomplete(f"machine fault, not the change's: {reason}") from reason


def card_names_check(files: RuleFiles) -> list[str]:
    allow = allowlist("card-names")
    changed = files.landing(allow, "data/card-store.tsv", *CARD_NAME_MODULES)
    return card_names.check(
        files.root, files.root / allow, card_names.current_index(), only=changed
    )


def check_inputs_check(files: RuleFiles) -> list[str]:
    changed = files.landing(module("check_inputs"))
    only = (
        changed
        if changed is not None and all(p.endswith(".rs") for p in changed)
        else None
    )
    return check_inputs.check(files.root, files.tracked, only=only)


def file_length_check(files: RuleFiles) -> list[str]:
    allow = allowlist("file-length")
    changed = files.landing(allow, module("file_length"))
    return file_length.check(files.root, files.root / allow, only=changed)


def literals_check(files: RuleFiles) -> list[str]:
    allow = allowlist("literals")
    changed = files.landing(allow, module("literals"), module("card_names"))
    return literals.check(files.root, files.root / allow, only=changed)


def scenario_guards_check(files: RuleFiles) -> list[str]:
    return scenario_guards.check(files.root, files.landing(module("scenario_guards")))


def module_idle_check(root: Path) -> list[str]:
    try:
        return module_idle.check(root)
    except module_idle.Incomplete as error:
        raise Incomplete(str(error)) from error


def test_modules_check(files: RuleFiles) -> list[str]:
    return test_modules.check(
        files.root, files.landing(module("test_modules"), module("card_names_lex"))
    )


def two_player_check(files: RuleFiles) -> list[str]:
    return two_player.check(files.root, files.landing(module("two_player")))


def board_door_check(files: RuleFiles) -> list[str]:
    return board_door.check(
        files.root, files.landing(module("board_door"), module("two_player"))
    )


def conventions_check(root: Path) -> list[str]:
    try:
        if not conventions.stale(conventions.DATA, conventions.PAGE):
            return []
    except ValueError as error:
        return [str(error)]
    page, data = conventions.PAGE, conventions.DATA
    return [
        f"{page.name} is stale: edit {data.name}, run `just conventions` and commit both"
    ]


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


def allowlist(name: str) -> str:
    return f"data/{name}-allowlist.json"


CARD_NAME_TREE: list[str] = tree(card_names.SCOPE)
CARD_NAME_MODULES: list[str] = [
    module(m) for m in ("card_names", "card_names_lex", "card_store")
]

CARD_NAME_INPUTS: list[str] = [
    *CARD_NAME_TREE,
    "engine/crates/**",
    "data/card-store.tsv",
    allowlist("card-names"),
    *CARD_NAME_MODULES,
]

SCENARIO_FIXTURE_INPUTS: tuple[str, ...] = (
    module("scenario_fixtures"),
    *CARD_NAME_MODULES,
)
PHASE_DRAFT_INPUTS: tuple[str, ...] = (
    f"{draft_scope.CARDS}/**",
    draft_scope.STORE,
    *(p + "**" if p.endswith("/") else p for p in draft_scope.SHARED),
)


def scenario_fixtures_check(files: RuleFiles) -> list[str]:
    changed = files.landing(*SCENARIO_FIXTURE_INPUTS)
    return scenario_fixtures.check(
        files.root, files.tracked if changed is None else changed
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
        "every-draft",
        "phase-drafts-daily",
        every_phase_draft_check,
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


def family_checks(family: str) -> list[Check]:
    return [c for c in CHECKS if c.family == family]


def listing(family: str, root: Path) -> list[dict[str, str | list[str]]]:
    # Ignite keys partial listings separately from the inventory used at the tip. Use Git
    # for the actual diff, including paths the launcher cannot pass as live files.
    files = RuleFiles(root)
    changed = None
    if family == "source" and "IGNITE_GATE_PATHS" in os.environ:
        changed = files.landing()
        # The family also hashes adapter dependencies shared across checks.
        if changed and any(p.startswith("tools/src/vellum_tools/") for p in changed):
            changed = None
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
        found = check.run(RuleFiles(files) if isinstance(files, Path) else files)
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
