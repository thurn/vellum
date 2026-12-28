"""`just set list` and `just set plan`: the cards printed under a set's code, reprints
included, and what its unwritten cards need.

The card store keeps one printing of a card, so a reprint is found in Scryfall's list of every
printing (`printed`). A card file lives with its first printing's set, so a reprint's file is in
another set's directory. Commander decks, bonus sheets and special guests have codes of their
own and are not part of the set.

A tier says how far Phase's translator gets on a card, not what Vellum's card vocabulary can
say: a card in any tier can still lack vocabulary. A blocker label stops counting against a
card when a card that someone wrote or read already has the same keyword or clause."""

from __future__ import annotations

import argparse
import gzip
import json
import re
import shlex
import sys
import tempfile
from collections.abc import Container, Iterable, Iterator, Sequence
from dataclasses import asdict, dataclass, field
from pathlib import Path
from typing import Literal, cast

from . import (
    card,
    card_files,
    card_store,
    catalogs,
    census,
    draft,
    nearest,
    paths,
    phase_data,
    phase_draft,
    render_diff,
    scryfall,
    set_drafts,
    set_groups,
    store_cards,
    system,
    vocabulary,
)

Json = card_store.Json
TIERS: tuple[str, ...] = ("store", "drafted", "composed", "vocabulary", "mechanism")
# The vocabulary names these keyword abilities by the builders that express them.
KEYWORD_BUILDERS = {
    "enchant": "Ability::spell",
    "protection": "Modification::AddProtection",
}
# The census names the event behind this Scryfall keyword action.
CENSUS_ALIASES = {"trigger:BecomeMonstrous": "Monstrosity"}
# Lower quartile of the best matches between clauses on different implemented cards
# (251 clauses at calibration). Match words and word pairs, with inflections folded.
NEAR = 1 / 6
BATCH_SIZE = 20


@dataclass(frozen=True)
class Group:
    kind: Literal["phase", "sentence"]
    label: str


@dataclass
class Plan:
    # The cards with a file that someone wrote or read.
    implemented: list[str] = field(default_factory=list)
    # The cards whose file is a Phase draft that nobody has read. `classify` sorts them into the
    # tiers like cards with no file, and `take_landed` moves them here.
    landed_drafts: list[str] = field(default_factory=list)
    tiers: dict[str, list[str]] = field(
        default_factory=lambda: {tier: [] for tier in TIERS}
    )
    vocabulary: dict[Group, dict[str, list[str]]] = field(default_factory=dict)
    mechanisms: dict[str, list[str]] = field(default_factory=dict)
    # Each blocker label that a written card already has, with one such card.
    examples: dict[str, str] = field(default_factory=dict)
    # The `drafted` tier by what a measuring run found, when the plan was given one.
    drafts: set_drafts.Drafts | None = None

    def take_landed(self, with_file: set[str]) -> None:
        """Takes the cards that have a file out of every list of cards still to write.

        A landed draft can be in any tier, because the translator that runs now may leave a
        clause of it unresolved.
        """
        for tier, names in self.tiers.items():
            self.landed_drafts += [name for name in names if name in with_file]
            self.tiers[tier] = [name for name in names if name not in with_file]
        self.landed_drafts.sort()
        for group, cards in list(self.vocabulary.items()):
            waiting = {name: cards[name] for name in cards if name not in with_file}
            if waiting:
                self.vocabulary[group] = waiting
            else:
                del self.vocabulary[group]
        for name in with_file & self.mechanisms.keys():
            del self.mechanisms[name]

    def groups(self) -> list[tuple[Group, dict[str, list[str]]]]:
        return sorted(
            self.vocabulary.items(),
            key=lambda pair: (-len(pair[1]), pair[0].label, pair[0].kind),
        )

    def packet(self, code: str, audit: dict[str, int]) -> Json:
        return {
            "set": code,
            "implemented": self.implemented,
            "landed_drafts": self.landed_drafts,
            "tiers": self.tiers,
            "vocabulary": [
                {
                    **asdict(group),
                    "sentence": next(iter(sentences.values()))[0],
                    "cards": list(sentences),
                    "sentences_by_card": sentences,
                }
                for group, sentences in self.groups()
            ],
            "mechanisms": self.mechanisms,
            "written_examples": self.examples,
            "drafts": None if self.drafts is None else self.drafts.packet(),
            "draft_audit": audit,
        }


def printed(codes: Sequence[str]) -> dict[str, set[str]]:
    """By set code, the Oracle ids of the cards with a printing under it, from one reading of
    Scryfall's bulk file of every English printing: the last one downloaded when a refresh
    fails.
    """
    try:
        path = scryfall.bulk_file("default_cards")
    except (OSError, LookupError, ValueError) as error:
        path = scryfall.cache_dir() / "default_cards.jsonl.gz"
        if not path.is_file():
            raise ValueError(
                f"Scryfall's list of printings is not cached and could not be fetched ({error})"
            ) from error
    found: dict[str, set[str]] = {code: set() for code in codes}
    # Only the lines that spell a code are parsed: the file has over 100,000.
    either = "|".join(re.escape(code) for code in found)
    spelled = re.compile(f'"set":"(?:{either})"')
    with gzip.open(path, "rt", encoding="utf-8") as lines:
        for line in lines:
            if spelled.search(line):
                row = cast(Json, json.loads(line))
                ids = found.get(str(row.get("set")))
                if ids is None:
                    continue
                # A reversible card has an Oracle id on each face instead.
                faces = cast(list[Json], row.get("card_faces", []))
                oracle_ids = (each.get("oracle_id") for each in (row, *faces))
                ids.update(str(each) for each in oracle_ids if each)
    return found


def members_of(codes: Sequence[str], store: Path) -> dict[str, list[Json]]:
    """By set code, the store's record of each card printed under it, first printings and
    reprints."""
    ids = printed(codes)
    found: dict[str, list[Json]] = {code: [] for code in ids}
    with card_store.Store(store) as opened:
        for kind, record in opened:
            if kind != "card":
                continue
            for code, records in found.items():
                if (
                    record.get("first_set") == code
                    or record.get("oracle_id") in ids[code]
                ):
                    records.append(record)
    return found


def members(code: str, store: Path) -> list[Json]:
    """The store's record of each card printed under `code`, first printings and reprints."""
    return members_of((code,), store)[code]


def read_object(path: Path) -> Json:
    try:
        return cast(Json, json.loads(path.read_text(encoding="utf-8")))
    except FileNotFoundError:
        return {}


def rules_clauses(record: Json) -> Iterator[str]:
    faces = render_diff.oracle_faces(record)
    names = [face.name for face in faces]
    for face in faces:
        context = render_diff.context_of(str(record["name"]), names, face.spell)
        yield from draft.clauses(face.text, context)


def keyword_key(name: str) -> str:
    return "".join(name.casefold().split()).replace("_", "")


def missing_keywords(cache: Path, sources: card.Sources) -> set[str]:
    # Use the census's aggregate kind names. The planner reads no Forge card script.
    entries = {entry.name for entry in vocabulary.entries(sources.vocabulary)}
    known = {keyword_key(word) for word in store_cards.keywords()}
    known.update(keyword_key(entry.rsplit("::", 1)[-1]) for entry in entries)
    known.update(key for key, entry in KEYWORD_BUILDERS.items() if entry in entries)
    known.update(
        keyword_key(kind.partition(":")[2])
        for kind, entry in census.coverage().items()
        if entry in entries
    )
    catalog = cast(dict[str, list[str]], read_object(catalogs.CATALOGS)["catalogs"])
    missing = {keyword_key(name) for name in catalog["keyword-abilities"]}
    report = read_object(cache / "census.json")
    for row in cast(list[Json], report.get("uncovered", [])):
        kind = str(row["kind"])
        category, _, name = kind.partition(":")
        if kind in CENSUS_ALIASES:
            missing.add(keyword_key(CENSUS_ALIASES[kind]))
        elif category in ("keyword", "effect"):
            missing.add(keyword_key(name))
    return missing - known


def sentences_of(text: str, context: render_diff.Context) -> Iterator[str]:
    """The sentences of rules text, normalised, with numbers and mana costs made alike."""
    for part in draft.SENTENCE.split(render_diff.normalize(text, context)):
        if part:
            yield re.sub(r"\d+|(?:\{[^}]+\})+", "#", part.casefold())


def context_for(record: Json) -> render_diff.Context:
    faces = render_diff.oracle_faces(record)
    spell = any(face.spell for face in faces)
    names = [face.name for face in faces]
    return render_diff.context_of(str(record["name"]), names, spell)


def tags(node: object, under: str = "") -> Iterator[str]:
    """The `<field>:<Tag>` of every tagged node in Phase's translation of a card."""
    if isinstance(node, list):
        for item in cast(list[object], node):
            yield from tags(item, under)
    elif isinstance(node, dict):
        fields = cast(Json, node)
        if under and isinstance(tag := fields.get("type"), str):
            yield f"{under}:{tag}"
        for key, value in fields.items():
            yield from tags(value, key)


@dataclass
class Written:
    """The keywords and rules sentences of the written cards, each with one card that has it."""

    keywords: dict[str, str] = field(default_factory=dict)
    sentences: dict[str, str] = field(default_factory=dict)
    # By keyword and Phase tag: a card with the keyword whose translation has the tag.
    tagged: dict[tuple[str, str], str] = field(default_factory=dict)

    def add(self, record: Json, translation: object) -> None:
        name = str(record["name"])
        for keyword in cast(list[str], record.get("keywords", [])):
            self.keywords.setdefault(keyword_key(keyword), name)
            for tag in tags(translation):
                self.tagged.setdefault((keyword_key(keyword), tag), name)
        context = context_for(record)
        for face in render_diff.oracle_faces(record):
            for sentence in sentences_of(face.text, context):
                self.sentences.setdefault(sentence, name)

    def keyword_use(self, sentence: str) -> str | None:
        """The example for a sentence whose whole instruction, after any cost or trigger
        condition, is one written keyword, such as "When ~ enters, earthbend #."."""
        instruction = re.sub(r'^[^:"]*: |^(?:when|whenever|at) [^,]*, ', "", sentence)
        use = re.fullmatch(
            r"(?:you may )?([a-z' -]+?)(?: #| x| target [^,.]+)?\.?", instruction
        )
        return self.keywords.get(keyword_key(use.group(1))) if use else None

    def tagged_use(self, sentence: str, label: str) -> str | None:
        """The example for a sentence that gives a keyword an amount or a target, as in
        "earthbend #, then draw a card.", when a written card with that keyword gets the same
        Phase tag `label`."""
        for (keyword, tag), card in self.tagged.items():
            if tag == label and re.search(
                rf"\b{re.escape(keyword)} (?:#|x\b|target\b)", sentence
            ):
                return card
        return None

    def example(self, group: Group, record: Json, clauses: Iterable[str]) -> str | None:
        """A written card that has what `group` blocks on this card, if there is one."""
        kind, _, tag = group.label.partition(":")
        if group.kind == "phase":
            if card := self.keywords.get(keyword_key(tag)):
                return card
        context = context_for(record)
        found: list[str] = []
        for clause in clauses:
            sentences = tuple(sentences_of(clause, context))
            if group.kind == "phase" and (
                uses := [
                    card
                    for sentence in sentences
                    if (card := self.tagged_use(sentence, group.label))
                ]
            ):
                found.extend(uses)
                continue
            for sentence in sentences:
                card = self.sentences.get(sentence)
                # A keyword instruction says nothing about an unknown cost or condition.
                if card is None and (group.kind == "sentence" or kind == "effect"):
                    card = self.keyword_use(sentence)
                if card is None:
                    return None
                found.append(card)
        return found[0] if found else None


def blockers(record: Json, missing: set[str]) -> list[str]:
    reasons: list[str] = []
    layout = str(record.get("layout"))
    if layout not in draft.DRAFTED_LAYOUTS:
        reasons.append(f"Layout {layout}")
    for keyword in cast(list[str], record.get("keywords", [])):
        if keyword_key(keyword) in missing:
            reasons.append(f"Keyword or action {keyword}")
    return reasons


def vocabulary_groups(
    unresolved: Iterable[draft.Clause], examples: list[set[str]]
) -> dict[Group, list[str]]:
    groups: dict[Group, list[str]] = {}
    clauses = tuple(unresolved)
    for clause in clauses:
        # A field the translator rejects (`<path>.<field>`) is translator work, not a
        # gap in the vocabulary, so only a Phase tag (`<field>:<Tag>`) names a group.
        if phase_draft.is_tag_kind(clause.node_kind):
            groups.setdefault(Group("phase", clause.node_kind), []).append(clause.text)
    if groups:
        return groups
    for clause in clauses:
        if clause.text == "Unmapped Phase data":
            continue
        words = nearest.words(clause.text, stemmed=True)
        if words and not any(
            nearest.overlap(words, sample) >= NEAR for sample in examples
        ):
            groups[Group("sentence", clause.text)] = [clause.text]
    return groups


def has_file(record: Json, files: Container[str]) -> bool:
    """Whether `files`, keyed by the name each card file is known by, holds the card. A
    double-faced or adventure card's file is known by its front face's name."""
    return str(record["name"]) in files or (
        record.get("layout") in draft.FACE_LAYOUTS
        and set_groups.file_name(record) in files
    )


def classify(
    records: list[Json],
    drafter: draft.Drafter,
    missing: set[str],
    phase_gaps: set[str],
) -> Plan:
    result = Plan()
    written = Written()
    examples: list[set[str]] = []
    phase = drafter.phase
    translations = {} if isinstance(phase, str) else phase
    with card_store.Store(drafter.sources.store) as store:
        for implemented in store.cards(drafter.files):
            name = str(implemented["name"]).casefold()
            written.add(implemented, translations.get(name))
            examples.extend(
                nearest.words(sentence, stemmed=True)
                for sentence in rules_clauses(implemented)
            )
    for record in records:
        name = str(record["name"])
        if has_file(record, drafter.files):
            result.implemented.append(name)
            continue
        reasons = blockers(record, missing)
        for keyword in cast(list[str], record.get("keywords", [])):
            label = f"Keyword or action {keyword}"
            example = written.keywords.get(keyword_key(keyword))
            if label in reasons and example:
                reasons.remove(label)
                result.examples[label] = example
        if reasons:
            result.tiers["mechanism"].append(name)
            result.mechanisms[name] = reasons
            continue
        if store_cards.complete(record) is not None:
            result.tiers["store"].append(name)
            continue
        proposal = drafter.draft(record, phase_gap=name.casefold() in phase_gaps)
        if proposal.complete:
            result.tiers["drafted"].append(name)
            continue
        unresolved = proposal.unresolved
        if record.get("layout") not in draft.DRAFTED_LAYOUTS:
            unresolved = tuple(draft.Clause(text, "") for text in rules_clauses(record))
        groups = vocabulary_groups(unresolved, examples)
        for group, sentences in list(groups.items()):
            if example := written.example(group, record, sentences):
                result.examples.setdefault(group.label, example)
                del groups[group]
        if groups:
            result.tiers["vocabulary"].append(name)
            for group, sentences in groups.items():
                result.vocabulary.setdefault(group, {})[name] = sentences
        else:
            result.tiers["composed"].append(name)
    return result


def draft_audit(records: list[Json], cache: Path) -> dict[str, int]:
    names = {str(record["name"]) for record in records}
    audit = read_object(cache / "phase" / "vellum-draft-results.json")
    checks: dict[str, Json] = {}
    for cohort in cast(dict[str, Json], audit.get("cohorts", {})).values():
        checks.update(cast(dict[str, Json], cohort.get("cards", {})))
    results = [checks[name] for name in names & checks.keys()]
    return {
        "checked": len(results),
        **{
            key: sum(row.get(key) is True for row in results)
            for key in ("drafted", "compiled", "exact")
        },
    }


def bead_lines(code: str, plan: Plan) -> Iterator[str]:
    def create(tier: str, title: str, description: str) -> str:
        return shlex.join(
            [
                "tk",
                "create",
                "--title",
                title,
                "--description",
                description,
                "--labels",
                tier,
            ]
        )

    for group, cards in plan.groups():
        examples = " ".join(
            f"{name} ({' / '.join(sentences)})" for name, sentences in cards.items()
        )
        yield create(
            "tier:high",
            f"{code}: cover {group.label}",
            "Review the missing clause against Vellum's vocabulary and the Comprehensive Rules. "
            f"Some cards also have other unresolved clauses. {examples}",
        )
    lands = [*plan.drafts.passes, *plan.drafts.provisional] if plan.drafts else []
    if lands:
        yield create(
            "tier:light",
            f"{code}: ingest the drafts that measurement lets in",
            f"Land these with `just card ingest --manifest`. {', '.join(sorted(lands))}",
        )
    for tier, label in (("drafted", "tier:light"), ("composed", "tier:light")):
        names = [name for name in plan.tiers[tier] if name not in lands]
        for index in range(0, len(names), BATCH_SIZE):
            cards = ", ".join(names[index : index + BATCH_SIZE])
            yield create(
                label,
                f"{code}: write {tier} cards {index // BATCH_SIZE + 1}",
                f"Follow the card-writing skill for each card in this batch. {cards}",
            )


def run_list(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    """Lists each set's cards. Several codes share one reading of the printings and of the card
    files, and each row then starts with its set's code."""
    asked = {str(code).lower(): str(code) for code in args.codes}
    sets = members_of(tuple(asked), sources.store)
    for code, records in sets.items():
        if not records:
            print(f"No cards printed in set {asked[code]!r}", file=sys.stderr)
    if any(sets.values()):
        landed = card_files.implemented(sources.cards, sources.store)
        read = draft.audited(landed)
        for code, records in sets.items():
            prefix = f"{code}\t" if len(sets) > 1 else ""
            for record in records:
                name = str(record["name"])
                status: list[str] = []
                if has_file(record, read):
                    status.append("implemented")
                elif has_file(record, landed):
                    status.append("Phase draft")
                if store_cards.complete(record) is not None:
                    status.append("store")
                print(f"{prefix}{name}\t{', '.join(status) or 'unwritten'}")
    return 0 if all(sets.values()) else 1


def planning_render(names: list[str]) -> render_diff.Rendered | str:
    """Use a local renderer when available so planning does not start a Rust build."""
    binary = system.exe(paths.RUN_TARGET / "debug" / "vellum_scenario")
    result = (
        render_diff.rendered(names, binary)
        if binary.is_file()
        else "No local renderer. Run `just card render --all` to enable rendered examples."
    )
    if isinstance(result, str):
        print(f"Rendered draft examples unavailable: {result}", file=sys.stderr)
    return result


def write_json(destination: Path, value: object) -> None:
    """Writes the file whole, so that a reader never sees half of it."""
    with tempfile.NamedTemporaryFile(
        mode="w", encoding="utf-8", dir=destination.parent, delete=False
    ) as output:
        temporary = Path(output.name)
        try:
            json.dump(value, output, ensure_ascii=False, indent=2)
            output.write("\n")
            output.close()
            temporary.replace(destination)
        finally:
            temporary.unlink(missing_ok=True)


def run_plan(args: argparse.Namespace, sources: card.Sources = card.Sources()) -> int:
    code = args.code.lower()
    try:
        release = str(read_object(phase_data.PIN).get("card_data_hash"))
        measured = [set_drafts.load(path, release) for path in args.measured]
    except ValueError as error:
        print(f"set plan: {error}", file=sys.stderr)
        return 1
    records = members(code, sources.store)
    if not records:
        print(f"No cards printed in set {args.code!r}", file=sys.stderr)
        return 1
    cache = paths.cache_root()
    drafter = draft.Drafter(sources, planning_render)
    if isinstance(drafter.phase, str):
        print(drafter.phase, file=sys.stderr)
        gaps: set[str] = set()
    else:
        coverage = phase_data.read_gaps()
        if isinstance(coverage, str):
            print(coverage, file=sys.stderr)
        gaps = set() if isinstance(coverage, str) else coverage
    if not (cache / "census.json").is_file():
        print(
            "Run `just census` to include its keyword and action gaps.", file=sys.stderr
        )
    plan = classify(records, drafter, missing_keywords(cache, sources), gaps)
    # A draft that ingest landed is a playable card, so no one need write it.
    landed = card_files.implemented(sources.cards, sources.store)
    plan.take_landed({str(r["name"]) for r in records if has_file(r, landed)})
    if measured:
        engine_names = {str(r["name"]): set_groups.file_name(r) for r in records}
        plan.drafts = set_drafts.sort(plan.tiers["drafted"], engine_names, measured)
    audit = draft_audit(records, cache)
    destination = cache / f"set-plan-{code}.json"
    write_json(destination, plan.packet(code, audit))
    # The drafts still to measure, in the form that `just card ingest --manifest` reads.
    unmeasured = sorted(
        plan.drafts.unmeasured if plan.drafts else plan.tiers["drafted"]
    )
    manifest = cache / f"set-plan-{code}-unmeasured.json"
    if unmeasured:
        write_json(manifest, unmeasured)
    else:
        manifest.unlink(missing_ok=True)

    summary = sys.stderr if args.beads else sys.stdout
    print(
        f"{code} · {len(records)} cards, "
        f"{sum(r.get('first_set') != code for r in records)} of them reprints"
        "\n\nTier          Cards",
        file=summary,
    )
    print(f"{'implemented':14}{len(plan.implemented):5}", file=summary)
    print(f"{'Phase drafts':14}{len(plan.landed_drafts):5}", file=summary)
    for tier in TIERS:
        print(f"{tier:14}{len(plan.tiers[tier]):5}", file=summary)
        if tier == "drafted" and plan.drafts:
            print("\n".join(plan.drafts.lines()), file=summary)
    print(
        f"\nPrior draft audit in this set · {audit['checked']} checked, "
        f"{audit['drafted']} complete, {audit['compiled']} compiled, {audit['exact']} rendered exactly",
        file=summary,
    )
    if plan.vocabulary:
        print("\nLargest vocabulary groups", file=summary)
        for group, cards in plan.groups()[:5]:
            print(f"{len(cards):5}  {group.label}", file=summary)
    if plan.examples:
        print(
            "\nBlockers that a written card already has, with an example", file=summary
        )
        for label, example in sorted(plan.examples.items()):
            print(f"  {label}: {example}", file=summary)
    print(
        "\nA tier says how far Phase's translator gets on a card. A card in any tier can "
        "still lack vocabulary.",
        file=summary,
    )
    print(f"\nWrote {destination}", file=summary)
    if unmeasured:
        print(f"Drafts to measure: {manifest}", file=summary)
    if args.beads:
        for line in bead_lines(code, plan):
            print(line)
    return 0


def register(sub: argparse._SubParsersAction[argparse.ArgumentParser]) -> None:
    commands = sub.add_parser(
        "set", help="list, plan and check a set's cards"
    ).add_subparsers(dest="set_command", required=True)
    listing = commands.add_parser(
        "list", help="list each card and its implementation status"
    )
    listing.add_argument("codes", nargs="+", metavar="code")
    listing.set_defaults(func=run_list)
    planner = commands.add_parser("plan", help="sort unwritten cards into tiers")
    planner.add_argument("code")
    planner.add_argument(
        "--measured",
        metavar="REPORT",
        type=Path,
        action="append",
        default=[],
        help="sort the drafted tier by this `just card ingest --measure` report "
        "(repeatable, oldest first)",
    )
    planner.add_argument(
        "--tickets",
        dest="beads",
        action="store_true",
        help="print draft ticket commands",
    )
    planner.add_argument(
        "--beads", dest="beads", action="store_true", help=argparse.SUPPRESS
    )
    planner.set_defaults(func=run_plan)
    from . import set_check, set_debt  # they import this module

    set_check.register(commands)
    set_debt.register(commands)
