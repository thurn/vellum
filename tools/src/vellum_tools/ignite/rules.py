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
from pathlib import Path, PurePosixPath

from .. import (
    banned,
    board_door,
    bounded_quantity,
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
    oracle_lists,
    paths,
    plan_references,
    rule_ownership,
    rulings,
    scenario_fixtures,
    scenario_guards,
    scryfall,
    thread_starts,
    two_player,
)

SELF = "tools/src/vellum_tools/ignite/rules.py"
SOURCE_MANIFEST = "ignite/checks/rules.toml"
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


class Incomplete(Exception):
    """The check could not run, so it has no verdict."""


Run = Callable[[Path], list[str]]


@dataclass(frozen=True)
class Check:
    name: str
    family: str
    run: Run
    # What the check reads beyond the family's own inputs.
    inputs: tuple[str, ...]
    # File-local checks use globs for the files they scan and literal paths for shared inputs.
    file_local: bool = False

    @property
    def full(self) -> str:
        return f"{self.family}:{self.name}"


def module(name: str) -> str:
    return f"tools/src/vellum_tools/{name}.py"


def tree(directories: Sequence[str]) -> list[str]:
    return [f"{d}/**" for d in directories]


def git(root: Path, *args: str) -> str:
    try:
        out = subprocess.run(
            ["git", "-C", str(root), *args], capture_output=True, text=True
        )
    except OSError as error:
        raise Incomplete(f"git did not run: {error}") from error
    if out.returncode != 0:
        raise Incomplete(f"git {' '.join(args)}: {out.stderr.strip()}")
    return out.stdout


def tracked(root: Path) -> list[str]:
    """Every file git knows or would add, relative to `root`."""
    return git(root, "ls-files", "-co", "--exclude-standard").splitlines()


def markdown_files(root: Path) -> list[str]:
    """Every Markdown file but the agent skills' (whose YAML front matter mdformat would
    rewrite)."""
    return [
        p
        for p in tracked(root)
        if p.endswith(".md") and not p.startswith(".agents/") and (root / p).is_file()
    ]


# The checks.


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


def conflict_markers_in(root: Path, files: Sequence[str]) -> list[str]:
    found = []
    for rel in files:
        path = root / rel
        if not path.is_file() or not rel.endswith(TEXT_SUFFIXES):
            continue
        for number, line in enumerate(path.read_text(errors="replace").splitlines(), 1):
            if MARKER.match(line):
                found.append(f"{rel}:{number}: conflict marker")
    return found


def landing_changes(
    root: Path, *shared: str, exact_base: str | None = None
) -> list[str] | None:
    """The paths the tree's changes since it left `IGNITE_BASE` touch, for a check that judges
    each file by itself: the base passed it, so only these can fail. None, to scan every file,
    without a base, in a tree with no change of its own (tip verification), when git cannot
    say what changed, and when a shared input, this module or its manifest decides how every
    file is judged.

    A whole-diff classifier passes an exact gate base to bypass those fallbacks and
    get every changed path, with Git failures propagated to the caller.
    """
    if exact_base is not None:
        return list(draft_scope.changed_paths(root, exact_base))
    base = os.environ.get("IGNITE_BASE")
    if not base:
        return None
    try:
        fork = draft_scope.fork_point(root, base)
        if fork is None:
            return None
        changed = list(draft_scope.changed_paths(root, fork))
    except draft_scope.GitFailed:
        return None
    return None if {SELF, SOURCE_MANIFEST, *shared}.intersection(changed) else changed


def conflict_markers(root: Path) -> list[str]:
    changed = landing_changes(root)
    files = tracked(root) if changed is None else changed
    return conflict_markers_in(root, [p for p in files if not p.endswith(".md")])


def markdown_conflict_markers(root: Path) -> list[str]:
    return conflict_markers_in(root, markdown_files(root))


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


def citations_code(root: Path) -> list[str]:
    changed = landing_changes(root, RULES_VERSION, module("citations"))
    if changed is None:
        return citations_in(root, markdown=False)
    only = [p for p in changed if not p.endswith(".md") and citations.cites(p)]
    only = [p for p in only if (root / p).is_file()]
    return citations.check(root, pinned_rules(root), only) if only else []


def discarded_push_check(root: Path) -> list[str]:
    shared = (module("discarded_push"), module("two_player"))
    return discarded_push.check(root, landing_changes(root, *shared))


def plan_references_check(root: Path) -> list[str]:
    changed = landing_changes(root, module("plan_references"))
    return plan_references.check(root, changed)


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
        escalations=root / "data" / "card-escalations.json",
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


def card_names_check(root: Path) -> list[str]:
    allowlist = root / "data" / "card-names-allowlist.json"
    return card_names.check(root, allowlist, card_names.current_index())


def check_inputs_check(root: Path) -> list[str]:
    return check_inputs.check(root, tracked(root))


def file_length_check(root: Path) -> list[str]:
    return file_length.check(root, root / "data" / "file-length-allowlist.json")


def literals_check(root: Path) -> list[str]:
    return literals.check(root, root / "data" / "literals-allowlist.json")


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


def scenario_fixtures_check(root: Path) -> list[str]:
    changed = landing_changes(root, *SCENARIO_FIXTURE_INPUTS)
    return scenario_fixtures.check(root, tracked(root) if changed is None else changed)


CHECKS: tuple[Check, ...] = (
    Check("commit-subject", "commit", commit_subject, ()),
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
    ),
    Check(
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
    ),
    Check(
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
        lambda root: scenario_guards.check(root),
        ("engine/cards/**", module("scenario_guards")),
    ),
    Check(
        "two-player",
        "source",
        lambda root: two_player.check(root),
        (*SCANNED_TREE, module("two_player")),
    ),
    Check(
        "board-door",
        "source",
        lambda root: board_door.check(root),
        (*RULES_TREE, module("board_door"), module("two_player")),
    ),
    Check(
        "bounded-quantity",
        "source",
        lambda root: bounded_quantity.check(root),
        (*tree(bounded_quantity.SCANNED), module("bounded_quantity")),
    ),
    Check(
        "choice-position",
        "source",
        lambda root: choice_position.check(root),
        (*tree(choice_position.SCANNED), module("choice_position")),
    ),
    Check(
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
    Check(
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
    Check(
        "rule-ownership",
        "source",
        rule_ownership_check,
        (
            *tree(rule_ownership.SOURCE_ROOTS),
            rule_ownership.ALLOWLIST,
            RULES_VERSION,
            module("rule_ownership"),
            module("citations"),
        ),
    ),
    Check(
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
    Check(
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
            "engine/crates/vellum_card/src/**",
            "engine/crates/vellum_card_text/src/**",
            module("rulings"),
        ),
    ),
    Check(
        "phase-drafts",
        "source",
        phase_drafts_check,
        PHASE_DRAFT_INPUTS,
    ),
    Check(
        "borrowed-drafts",
        "phase-drafts-borrowed",
        borrowed_drafts_check,
        PHASE_DRAFT_INPUTS,
    ),
    Check(
        "every-draft",
        "phase-drafts-daily",
        every_phase_draft_check,
        PHASE_DRAFT_INPUTS,
    ),
    Check(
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
    Check(
        "citations-docs",
        "markdown",
        citations_docs,
        (*CITED_DOCS, RULES_VERSION, module("citations")),
    ),
    Check(
        "justfile-format",
        "repository",
        justfile_format_check,
        ("justfile", module("justfile_format")),
    ),
    Check(
        "conventions",
        "repository",
        conventions_check,
        (
            "data/ui-conventions.json",
            "data/arena-motion.json",
            "docs/ui-conventions.md",
            module("conventions"),
        ),
    ),
)


def family_checks(family: str) -> list[Check]:
    return [c for c in CHECKS if c.family == family]


def matching(root: Path, patterns: Sequence[str]) -> list[str]:
    """`patterns` without the wildcard patterns that match no tracked file. Ignite refuses a
    check whose input pattern matches nothing, and a check that scans every file of some
    extensions under several roots names patterns such as `docs/*.py` that match nothing today.
    A file added later where such a pattern would match is covered once the pattern is listed
    again, which any change to the check's other inputs causes."""
    kept: list[str] = []
    for pattern in patterns:
        plain_tree = pattern.endswith("/**") and "*" not in pattern[: -len("/**")]
        if "*" not in pattern or plain_tree:
            kept.append(pattern)
        elif git(
            root, "ls-files", "-co", "--exclude-standard", "--", f":(glob){pattern}"
        ):
            kept.append(pattern)
    return kept


def listing(family: str, root: Path) -> list[dict[str, str | list[str]]]:
    # Ignite keys partial listings separately from the inventory used at the tip. Use Git
    # for the actual diff, including paths the launcher cannot pass as live files.
    changed = None
    if family == "source" and "IGNITE_GATE_PATHS" in os.environ:
        changed = landing_changes(root)
        # The family also hashes adapter dependencies shared across checks.
        if changed and any(p.startswith("tools/src/vellum_tools/") for p in changed):
            changed = None
    lines: list[dict[str, str | list[str]]] = []
    for c in family_checks(family):
        inputs: Sequence[str] = c.inputs
        if changed is not None:
            touched = tuple(
                p
                for p in changed
                if any(PurePosixPath(p).full_match(i) for i in inputs)
            )
            if not touched:
                continue
            if c.file_local:
                shared = tuple(p for p in inputs if "*" not in p)
                if not set(shared).intersection(touched):
                    live = [p for p in touched if (root / p).is_file()]
                    inputs = [*shared, *live]
        line: dict[str, str | list[str]] = {
            "check": c.full,
            "inputs": [SELF, *matching(root, inputs)],
        }
        if c.name in DIGESTS:
            line["digest"] = DIGESTS[c.name](root)
        lines.append(line)
    return lines


def result(check: Check, root: Path) -> dict[str, object]:
    """One check's result line."""
    try:
        found = check.run(root)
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
    lines = [result(check, paths.REPO) for check in chosen]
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
