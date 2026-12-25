"""Several targets that `b13_multi` and `b14_multi` do not read.

- "Tap up to two target creatures. ... those creatures": Phase writes `TrackedSet`, which
  is every target of the one instance of "target" before it.
- "... and up to one other target creature gets +0/+2": a later link of a spell with its
  own "up to one".
- "Choose up to one —" on a triggered ability: Phase writes the number of modes in
  `multi_target` too, and the fewest as zero.
- "Return up to two Rat creature cards from your graveyard to your hand": no word
  "target", so the cards are chosen as the ability resolves and never targeted.
"""

from __future__ import annotations

import json
import re
from collections.abc import Callable
from typing import cast

from ..build import Ability, Build, Target
from ..card import COUNTS, MAX_PICKS
from ..effects import effect
from ..node import Json, Node, Unsupported
from ..registry import (
    EFFECT_CHOICES,
    FOLDS,
    MODAL_ABILITIES,
    QUANTITIES,
    TARGET_COUNTS,
    TARGET_SETS,
    TARGETS,
    ModalReader,
    Reader,
    TargetReader,
)
from ..target_counts import TargetCounts
from ..target_numbers import later_target

# Imported first, so that the readers wrapped here are registered.
from . import b1_distinct_targets as b1_distinct_targets
from . import b13_later as b13_later
from . import b13_modal as b13_modal
from . import b13_multi as b13_multi
from . import b14_choices as b14_choices
from . import b14_multi as b14_multi

# A spec that can take more than one target.
SEVERAL: re.Pattern[str] = re.compile(
    r"TargetSpec::(?:up_to\(|exactly\(|up_to_x\(|exactly_x\()"
    r"|\.range\(\d+, (?!1\))|\.for_each_(?:opponent|player)\(\)"
)
THOSE: re.Pattern[str] = re.compile(
    r"\b(?:those (?:creatures|permanents|lands|artifacts)|them)\b", re.IGNORECASE
)
# The counts of "up to one", as `shapes.card` writes them.
UP_TO_ONE: Json = {"min": 0, "max": 1}

# The one-object choice that `b13_choice` writes.
ONE_CHOICE: re.Pattern[str] = re.compile(
    r"\bchoose\(you\(\), (?P<among>.*), Prompt::new\(Purpose::Choose\)\.most\(1\)"
    r"(?P<places>\.places\(Place::\w+, Place::None\))?\), "
)
CHOSEN_UP_TO: re.Pattern[str] = re.compile(
    r"\b(?:return|exile) (?:up to \w+|any number of) (?![^.]*\btarget\b)", re.IGNORECASE
)

Choice = Callable[[str, Node, Build], Reader | None]
CountsReader = Callable[[object, bool], TargetCounts]
ModeCounter = Callable[[object, object, int, object], tuple[str, str]]


def those_targets(previous: TargetReader) -> TargetReader:
    """ "Those creatures" right after one instruction that targeted several."""

    def read(node: Node, build: Build, up_to: TargetCounts | None) -> Target:
        try:
            return previous(node, build, up_to)
        except Unsupported:
            if (
                len(build.chain) != 1
                or len(build.targets) != 1
                or not SEVERAL.search(build.targets[0])
                or not THOSE.search(build.description)
            ):
                raise
        node.take("id")
        return Target(objects="target()", kind="Parent")

    return read


def says_up_to_one(link: Node) -> bool:
    value = link.fields.get("multi_target")
    return value == UP_TO_ONE


def up_to_one_chain(chain: list[Node], build: Build) -> str | None:
    """A sequence in which a later link targets "up to one" of its own. Declines, before
    reading anything, any other chain."""
    first, links = chain[0], chain[1:]
    counted = [says_up_to_one(link) for link in links]
    marked = [b1_distinct_targets.link_target_marked(link) for link in chain]
    if (
        not any(counted)
        or any(
            link.fields.get("multi_target") is not None and not one
            for link, one in zip(links, counted)
        )
        # Without "another target", the ordinary path counts each link's targets.
        or not any(marked)
        or marked[0]
        or not b1_distinct_targets.is_spell(build)
        or build.description.lower().count("up to one ") != sum(counted)
    ):
        return None
    expressions = [
        b1_distinct_targets.read_link(
            first.take("effect"), first.take("duration"), build
        )
    ]
    first.finish()
    for link, one, another in zip(links, counted, marked[1:]):
        link.expect("kind", "Spell")
        for key, expected in b1_distinct_targets.EXPECTED.items():
            if key != "optional_targeting":
                link.expect(key, expected)
        optional = link.take("optional_targeting", False)
        if optional is not False and not (one and optional is True):
            raise Unsupported(
                "sub_ability: optional targeting",
                "sub_ability.optional_targeting",
            )
        link.take("multi_target")
        link.take("sub_ability")
        link.take("description")
        value = link.take("effect")
        before = len(build.targets)
        if another:
            expression = b1_distinct_targets.read_link(
                value, link.take("duration"), build
            )
        else:
            expression = effect(Node(value, "effect"), build, link.take("duration"))
            if len(build.targets) > before:
                expression = later_target({"effect": value}, expression, before, build)
        link.finish()
        if one:
            if len(build.targets) != before + 1:
                raise Unsupported(
                    "sub_ability.multi_target: the effect added no target",
                    "sub_ability.multi_target@target",
                )
            spec = build.targets[-1].removesuffix(".distinct()")
            suffix = build.targets[-1][len(spec) :]
            counts = TargetCounts(0, 1)
            build.targets[-1] = b13_multi.counted_spec(spec, counts) + suffix
        expressions.append(expression)
    return f"sequence(&[{', '.join(expressions)}])"


def up_to_modes(previous: ModeCounter) -> ModeCounter:
    """ "Choose up to one —": none may be chosen."""

    def count_of(
        least: object, most: object, count: int, constraints: object
    ) -> tuple[str, str]:
        if (
            type(least) is int
            and least == 0
            and type(most) is int
            and 1 <= most <= min(count, MAX_PICKS)
            and constraints in (None, [])
        ):
            picks = f"ModeCount::up_to(&Amount::Fixed({most}), {count})"
            return f"Choose up to {COUNTS[most]} —", picks
        return previous(least, most, count, constraints)

    return count_of


def mode_targets(previous: ModalReader) -> ModalReader:
    """Drops the `multi_target` that only repeats how many modes may be chosen."""

    def read(value: Json, build: Build, trigger: str) -> Ability:
        modal = value.get("modal")
        if isinstance(modal, dict) and value.get("multi_target") is not None:
            chosen = cast(Json, modal)
            most = chosen.get("max_choices")
            repeated = value["multi_target"]
            if chosen.get("min_choices") != 0 or repeated != {"min": 0, "max": most}:
                raise Unsupported(
                    "modal.multi_target: not the number of modes", "modal.multi_target"
                )
            value = {k: v for k, v in value.items() if k != "multi_target"}
        return previous(value, build, trigger)

    return read


def choose_several(previous: Choice) -> Choice:
    """Objects chosen as the ability resolves, up to the number `multi_target` gives."""

    def choose(kind: str, code: Node, build: Build) -> Reader | None:
        found: Reader | None = previous(kind, code, build)
        if found is None or kind not in ("Bounce", "ChangeZone"):
            return found
        one_object: Reader = found

        def read(code: Node, build: Build) -> str:
            counts = build.chosen_counts
            if (
                counts is None
                or counts.x
                or counts.distribute is not None
                or counts.least
                or build.optional
                # "Until this leaves the battlefield" is `b14_choices`' own.
                or build.scope.duration is not None
                or not CHOSEN_UP_TO.search(build.description)
            ):
                return one_object(code, build)
            build.chosen_counts = None
            one = one_object(code, build)
            most: str = "u8::MAX" if counts.most is None else str(counts.most)

            def several(choice: re.Match[str]) -> str:
                return (
                    "Effect::ChooseCards { player: you(), "
                    f"among: {choice['among']}, count: Amount::Fixed({most}), "
                    "limit: PickLimit::UpTo, prompt: Prompt::new(Purpose::Choose)"
                    f"{choice['places'] or ''} }}, "
                )

            written, replaced = ONE_CHOICE.subn(several, one)
            if replaced != 1:
                raise Unsupported(
                    "choice: not one choice to widen", "ability.multi_target@choice"
                )
            build.uses.add("use vellum_card::PickLimit;")
            return written

        return read

    return choose


def returned_this_way(previous: Reader) -> Reader:
    """ "The number of Mountains returned this way": all that the choice before returned."""

    def read(node: Node, build: Build) -> str:
        counted = node.fields.get("filter")
        if (
            node.fields.get("caused_by") is None
            and isinstance(counted, dict)
            and build.chain == ["Bounce"]
            and "returned this way" in build.description.lower()
        ):
            node.take("filter")
            node.take("caused_by")
            return "Amount::ThatMany"
        return previous(node, build)

    return read


QUANTITIES.readers["FilteredTrackedSetSize"] = returned_this_way(
    QUANTITIES.reader("FilteredTrackedSetSize")
)
EFFECT_CHOICES.readers[EFFECT_CHOICES.readers.index(b14_choices.choice)] = (
    choose_several(b14_choices.choice)
)
TARGETS.readers["TrackedSet"] = those_targets(TARGETS.reader("TrackedSet"))
# Before `distinct_chain`, which refuses a link with its own counts.
FOLDS.readers.insert(0, up_to_one_chain)
setattr(b13_modal, "mode_count", up_to_modes(b13_modal.mode_count))
MODAL_ABILITIES.readers["modal"] = mode_targets(MODAL_ABILITIES.reader("modal"))
# `Effect::SwitchPt` switches every object it is given.
TARGET_SETS.register("SwitchPT", b13_multi.counted)
# "Distribute X +1/+1 counters among any number of" says what "divided as you choose among
# any number of" says.
b14_multi.ANY_NUMBER = "among any number of "


def named_bounds(previous: CountsReader) -> CountsReader:
    """Names the bounds that no `TargetSpec` constructor says, for the coverage report."""

    def read(multi_target: object, optional: bool) -> TargetCounts:
        try:
            return previous(multi_target, optional)
        except Unsupported as error:
            if error.node_kind != "ability.multi_target@range":
                raise
            raw = cast(Json, multi_target) if isinstance(multi_target, dict) else {}
            most = raw.get("max")
            if not isinstance(most, dict):
                raise
            kind = (
                "ability.multi_target@exactly-per-player"
                if raw.get("min") == 1 and "PlayerCount" in json.dumps(most)
                else "ability.multi_target@range-quantity"
            )
            raise Unsupported(f"{kind}: no `TargetSpec` constructor", kind) from error

    return read


TARGET_COUNTS.readers["multi_target"] = named_bounds(
    TARGET_COUNTS.reader("multi_target")
)
