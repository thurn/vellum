"""How much of a session each card of the Proven Sprint gets: its level of depth.

A line under `moves` in `data/proven-sprint.json` sets a card's level. For every other card the
first of these wins. It is *Deep* if no oracle confirmed it, one of its mechanics is on few
cards, or it uses a vocabulary entry that no other card file uses, or one that the bug history
names often for the number of card files that use it. It is *Standard* if it has a choice, a
trigger, a replacement effect, hidden information or X, an oracle confirmed only some of its
scenarios, its generated text differs from its Oracle text, or it uses a vocabulary entry that
isn't checked. Every other card is *Plain*. A vocabulary entry is an `Owner::name` in the
card's file.

The bugs are divided by the card files because a count alone marks the commonest words:
`Filter::Whose` has three bugs and is in thousands of files. That made over half of all cards
Deep, which the sprint can't pay for.

An entry is checked when `data/proven/checked-vocabulary.txt` names it, or a Deep or Standard
card that an oracle confirmed uses it. The file is written once, from the card files without a
provisional line (`python -m vellum_tools.sprint.depth`), and then frozen: a card that is read
as Plain and loses its line proves nothing about its vocabulary.
"""

from __future__ import annotations

import json
import re
from collections import Counter
from collections.abc import Callable, Iterable, Mapping
from dataclasses import dataclass, field
from fnmatch import translate
from pathlib import Path
from typing import cast

from .. import card_files, card_store, paths, provisional
from . import calendar

Json = card_store.Json
BUGS: Path = paths.REPO / "docs" / "bugs.md"
ALLOWLIST: Path = paths.REPO / "data" / "card-text-allowlist.json"
DEEP, STANDARD, PLAIN = "Deep", "Standard", "Plain"
LEVELS: tuple[str, ...] = (DEEP, STANDARD, PLAIN)
# A mechanic on fewer cards than this is rare.
RARE = 10
# A vocabulary entry is suspect when this many bugs name it, and at least one bug for each
# `FILES_A_BUG` card files that use it.
OFTEN = 3
FILES_A_BUG = 100
CHECKED: Path = paths.REPO / "data" / "proven" / "checked-vocabulary.txt"

# What in a card's definition says that it has a choice, a trigger, a replacement effect, hidden
# information or X. A word with `::` is a vocabulary entry. Any other is a function or method of
# the card vocabulary, which says the same in fewer words. `*` stands for any rest of a name.
ASKS: Mapping[str, str] = {
    "a choice": """
        may* *_may *_may_* choose* *_choose* chooses_* picks* any_number optional
        unless* *unless_* TargetSpec::up_to* CastingOption::* ChoiceEffect::* Pick::*
        ChosenKind::* Prompt::new Purpose::* Taken::* Modal::* Mode::* Ability::modal
        Ability::activated_modal Found::* search* *_search* discard* Effect::Discard
        Effect::Choice Effect::May* Effect::ChooseCards Effect::Proliferate proliferate
        Effect::SacrificeChosen sacrifice_chosen sacrifice_another sacrifice_half
        CostPart::sacrifice* CostPart::discard* CostPart::exile* CostPart::remove_any*
        CostPart::tap_n CostPart::OneOf CostPart::Chosen CostAction::* ManaSet::any_color
        any_color add_mana_of_one_color add_counter_of_choice modify_by_choice villainous_choice
        distribute_* deal_divided* *_divided keep_* populate amass connives* explore learn
        venture clash* if_you_win_the_clash backup* Ability::backup
    """,
    "a trigger": """
        Trigger::* TriggerEvent::* Ability::triggered when_* whenever_* reflexive* delay*
        partner_with_trigger grant_trigger* extra_turn_with_trigger triggers_* Ability::ward
        Ability::prowess Ability::chapter* Ability::cumulative_upkeep Ability::echo
        Ability::exalted Ability::flanking Ability::persist Ability::undying Ability::myriad
        Ability::storm Ability::cascade Ability::soulshift Ability::exploit Ability::evolve
        Ability::bushido Ability::modular* Ability::when_cycled Ability::madness
        Ability::suspend Ability::rebound Ability::evoke Ability::siege Ability::daybound
        Ability::nightbound Ability::start_your_engines Ability::renown Ability::bloodthirst
        Ability::soulbond* Ability::encore* Ability::unearth* firebending living_weapon
        for_mirrodin job_select cipher fabricate heroic landfall magecraft enrage inspired
        battalion boast
    """,
    "a replacement": """
        Replacement::* Rewrite::* Prevention::* Ability::replacing replace_* prevent_*
        redirect_* exile_instead_* exiled_instead regenerate* enters_with_*
        Ability::bloodthirst
    """,
    "hidden information": """
        reveal* *_reveal* look_at dig* scry surveil investigate FaceDownEffect::*
        KeywordEffect::FaceDown LibraryPosition::* Effect::Search* Effect::Dig Effect::Scry
        Effect::Reveal* Effect::manifest_top manifest* turn_face_* top_of_library* mill
        discover fateseal
    """,
    "X": """
        Amount::X TargetSpec::*_x CostPart::*_x CostPart::*_x_* Ability::sized_by_x
        ManaCost::X Cost::loyalty_x PaidAmount::* StatValue::X x x_* *_x *_x_*
    """,
}
ASKED: re.Pattern[str] = re.compile(
    "|".join(translate(word) for words in ASKS.values() for word in words.split())
)
CHOICE: re.Pattern[str] = re.compile(
    "|".join(translate(word) for word in ASKS["a choice"].split())
)
CALL: re.Pattern[str] = re.compile(r"(?<![\w:])([a-z_]\w*)\(")
SCENARIOS = '#[cfg(feature = "scenarios")]'

ENTRY: re.Pattern[str] = re.compile(r"\b([A-Z]\w*)::([A-Za-z_]\w*)")
# Comments and string literals, which may name an entry that the definition doesn't use.
PROSE: re.Pattern[str] = re.compile(r'//[^\n]*|"(?:[^"\\]|\\.)*"')
SPAN: re.Pattern[str] = re.compile(r"`([^`]+)`")


@dataclass(frozen=True)
class Facts:
    """What the whole pool says about one card's mechanics and vocabulary."""

    # How many implemented cards have each mechanic.
    carriers: Mapping[str, int]
    # How many card files use each vocabulary entry.
    files: Mapping[str, int]
    # The checked entries.
    checked: frozenset[str]
    # The entries that the bug history names often for their use.
    suspect: frozenset[str]
    # The cards whose generated text differs from their Oracle text.
    differs: frozenset[str]


def entries(source: str) -> frozenset[str]:
    """The vocabulary entries of a card file. `Printed::` names the card itself."""
    return frozenset(
        f"{owner}::{name}"
        for owner, name in ENTRY.findall(PROSE.sub(" ", source))
        if owner not in ("Printed", "Self")
    )


def _says(source: str, wanted: re.Pattern[str]) -> bool:
    definition = PROSE.sub(" ", source.split(SCENARIOS)[0])
    words = entries(definition) | set(CALL.findall(definition))
    return any(wanted.match(word) for word in words)


def asks(source: str) -> bool:
    """Whether the definition of a card file has a word of `ASKS`. Its scenarios don't count."""
    return _says(source, ASKED)


def chooses(source: str) -> bool:
    """Whether the definition of a card file asks a player to choose something."""
    return _says(source, CHOICE)


def suspects(history: str, files: Mapping[str, int]) -> frozenset[str]:
    """The entries that bugs of this history name often, in backticks, for the number of card
    files that use them. A bug is a top-level list item."""
    named: Counter[str] = Counter()
    for bug in re.split(r"^- ", history, flags=re.M)[1:]:
        spans = " ".join(SPAN.findall(bug))
        named.update({f"{owner}::{name}" for owner, name in ENTRY.findall(spans)})
    return frozenset(
        entry
        for entry, count in named.items()
        if count >= OFTEN and count * FILES_A_BUG >= files.get(entry, 0)
    )


def level(
    name: str,
    words: Iterable[str],
    mechanics: Iterable[str],
    vocabulary: frozenset[str],
    asking: bool,
    facts: Facts,
) -> str:
    """The level that the rule gives a card with these words on its provisional line. `asking`
    is what `asks` says of its file."""
    if (
        provisional.NO_ORACLE in words
        or any(facts.carriers.get(m, 0) < RARE for m in mechanics)
        or any(facts.files.get(e, 0) <= 1 or e in facts.suspect for e in vocabulary)
    ):
        return DEEP
    if (
        asking
        or provisional.ORACLE_GAP in words
        or name in facts.differs
        or not vocabulary <= facts.checked
    ):
        return STANDARD
    return PLAIN


def confirmed_cards() -> frozenset[str]:
    """The cards whose row in the files of outcomes says `Deep` or `Standard` and
    `confirmed`. Nothing reads those files yet: their reader, `outcomes.read`, is called here.
    """
    return frozenset()


@dataclass(frozen=True)
class Pool:
    """The implemented cards, read once."""

    facts: Facts
    records: Mapping[str, Json]
    texts: Mapping[str, str]
    # The level that a line under `moves` gives a card.
    moves: Mapping[str, str] = field(default_factory=dict[str, str])

    def level(self, name: str) -> str:
        return self.moves.get(name) or level(
            name,
            provisional.words(self.texts[name]),
            calendar.mechanics_of(self.records[name]),
            entries(self.texts[name]),
            asks(self.texts[name]),
            self.facts,
        )

    def provisional(self) -> dict[str, Json]:
        """The record of each card whose file has a `// Provisional` line."""
        return {
            name: record
            for name, record in self.records.items()
            if provisional.LINE.search(self.texts[name])
        }


def _texts(cards: Path, store: Path) -> dict[str, str]:
    files = card_files.implemented(cards, store)
    return {name: files[name].read_text(encoding="utf-8") for name in sorted(files)}


def write_checked(
    out: Path = CHECKED,
    cards: Path = card_files.CARDS,
    store: Path = card_store.STORE,
) -> None:
    """Writes the entries of the card files without a provisional line, one to a line."""
    found: set[str] = set()
    for text in _texts(cards, store).values():
        if not provisional.LINE.search(text):
            found |= entries(text)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text("".join(f"{e}\n" for e in sorted(found)), encoding="utf-8")


def read(
    cards: Path = card_files.CARDS,
    store: Path = card_store.STORE,
    bugs: Path = BUGS,
    allowlist: Path = ALLOWLIST,
    checked: Path = CHECKED,
    sprint: Path = calendar.SPRINT,
    confirmed: Callable[[], frozenset[str]] = confirmed_cards,
) -> Pool:
    texts = _texts(cards, store)
    names = list(texts)
    with card_store.Store(store) as opened:
        records = dict(zip(names, opened.cards(names)))
    found = {name: entries(text) for name, text in texts.items()}
    used: Counter[str] = Counter()
    for vocabulary in found.values():
        used.update(vocabulary)
    carriers: Counter[str] = Counter(
        m for record in records.values() for m in calendar.mechanics_of(record)
    )
    proven = frozenset[str]().union(
        *(found[name] for name in confirmed() if name in found)
    )
    facts = Facts(
        carriers,
        used,
        frozenset(checked.read_text(encoding="utf-8").split()) | proven,
        suspects(bugs.read_text(encoding="utf-8"), used),
        frozenset(cast(Json, json.loads(allowlist.read_text(encoding="utf-8")))),
    )
    return Pool(facts, records, texts, calendar.moves(sprint))


if __name__ == "__main__":
    write_checked()
