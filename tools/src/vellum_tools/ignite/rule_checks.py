"""What each of the rules adapter's checks does: the findings of one rule, one function each.
`rules.py` holds the table of checks and runs them."""

from __future__ import annotations

import hashlib
import os
import re
import subprocess
import sys
import uuid
from collections.abc import Sequence
from pathlib import Path

from .. import (
    board_door,
    card_diverge,
    card_names,
    check_inputs,
    citations,
    conventions,
    discarded_push,
    file_length,
    function_length,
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
    two_player,
)
from .rule_files import (
    Incomplete,
    RuleFiles,
    git,
)

RULES_VERSION = "data/rules-version.json"


COMMIT: re.Pattern[str] = re.compile(
    r"^(feat|fix|perf|refactor|test|docs|build|ci|chore|style|revert)"
    r"(\([a-z0-9-]+\))?!?: \S"
)


COMMIT_MAX = 60


FORMER_LINE: re.Pattern[str] = re.compile(r"^// Phase draft ", re.M)


MARKER: re.Pattern[str] = re.compile(r"^(<{7}|>{7}|={7})( |$)")


# How many problem lines a result quotes.
QUOTED = 20


LOCATION: re.Pattern[str] = re.compile(r"^(\S+?:\d+)(?::|\s|$)")


TEXT_SUFFIXES = (".py", ".rs", ".md", ".toml", ".json", ".ts", ".tsx", ".css", ".html")


def module(name: str) -> str:
    return f"tools/src/vellum_tools/{name}.py"


CARD_NAME_MODULES: list[str] = [
    module(m) for m in ("card_names", "card_names_lex", "card_store")
]
SCENARIO_FIXTURE_INPUTS: tuple[str, ...] = (
    module("scenario_fixtures"),
    *CARD_NAME_MODULES,
)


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
    base = os.environ.get("IGNITE_BASE")
    return file_length.check(files.root, files.root / allow, only=changed, base=base)


def function_length_check(files: RuleFiles) -> list[str]:
    allow = allowlist("function-length")
    parser = (module("rust_items"), module("card_names_lex"))
    changed = files.landing(allow, module("function_length"), *parser)
    return function_length.check(files.root, files.root / allow, only=changed)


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


def allowlist(name: str) -> str:
    return f"data/{name}-allowlist.json"


def scenario_fixtures_check(files: RuleFiles) -> list[str]:
    changed = files.landing(*SCENARIO_FIXTURE_INPUTS)
    return scenario_fixtures.check(
        files.root, files.tracked if changed is None else changed
    )
