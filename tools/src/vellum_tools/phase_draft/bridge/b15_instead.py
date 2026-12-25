"""How a card prints an instruction that replaces the one before it, and an ability word in the
middle of a spell.

"Draw two cards. / Landfall — If you had a land enter the battlefield under your control
this turn, draw three cards instead." is one `Effect::If` with both branches
(`b10_condition_instead.py`). An ability word has no rules meaning (CR 207.2c), so the word,
and which of the two instructions the card says first, go only into the face's
`FlavorWord`s:

- `instead_if` and `instead_last`: the condition before the alternative, or after it. They
  are written for an alternative that begins with an ability word, and for one of an
  activated ability, with an empty word.
- `last`: a word before the last sentence of a spell, where that sentence is an instruction
  of its own ("Addendum — If you cast this spell during your main phase, ...").

An activated ability's alternative is a link of the kind `Activated` with no cost.
"""

from __future__ import annotations

import copy
import json
import re
from collections.abc import Sequence
from typing import cast

from ..amounts import condition as read_condition
from ..build import Ability, Build
from ..node import Json, Node, Unsupported

# "[word] — [sentence]".
WORD: re.Pattern[str] = re.compile(r"(?P<word>[A-Z][^—.:]*?) — (?P<rest>.+)", re.DOTALL)
# The renderer says "if you attacked this turn" with no word for raid, and "Void" from its
# condition.
UNSAID = ("Raid", "Void")


def activated_link(link: Node, build: Build) -> bool:
    """Whether `link` is an alternative of an activated ability, which `instruction_fields`
    then reads as it does one of a spell or trigger."""
    if link.fields.get("kind") != "Activated" or build.of_spell or build.trigger_mode:
        return False
    if link.fields.get("cost") is not None:
        raise Unsupported("ConditionInstead: a cost", "condition:ConditionInstead@cost")
    link.fields["kind"] = "Spell"
    return True


def note_wording(text: str, activated: bool, others: bool, build: Build) -> None:
    """Notes on `build` how `text`, the sentence of the alternative or the whole ability,
    says it, where a face has to record that. `others` is whether the ability has further
    instructions."""
    found = WORD.fullmatch(text)
    word = found["word"] if found and not activated else ""
    if not activated and (not word or word in UNSAID):
        return
    sentences = [
        part
        for part in re.split(r"(?<=\.)\s+", text)
        if re.search(r"\binstead\b", part)
    ]
    if len(sentences) != 1 or others:
        raise Unsupported(
            "ConditionInstead: the sentence is not said",
            "condition:ConditionInstead@words",
        )
    last = re.search(r"\binstead if\b", sentences[0]) is not None
    leads = re.search(r"(?:^|— )if\b", sentences[0], re.IGNORECASE) is not None
    # "If [condition], instead [alternative]." is another order of words.
    if last == leads or not (last or sentences[0].rstrip(" .").endswith("instead")):
        raise Unsupported(
            "ConditionInstead: where the condition is said",
            "condition:ConditionInstead@words",
        )
    build.later_word = ("instead_last" if last else "instead_if", word)


def later_word(body: Sequence[Ability]) -> tuple[str, str] | str | None:
    """The `Ability.later_word` of the spell ability that the abilities `body` make
    together, or why no face can say it."""
    found = [one.later_word for one in body if one.later_word is not None]
    found += [("last", one.flavor_word) for one in body[1:] if one.flavor_word]
    if not found:
        return None
    # The renderer finds the word's sentence as the last one, so it must be all that the last
    # ability says. An ability word's condition also covers every sentence after it, which
    # several instructions would not say.
    if len(found) > 1 or (
        found[0][0] == "last"
        and (not body[-1].flavor_word or len(body[-1].effects) != 1)
    ):
        return "A word inside a spell ability"
    return found[0]


def face_words(abilities: Sequence[Ability]) -> list[str]:
    """The `FlavorWord` expressions of a face with `abilities`."""

    def said(method: str, index: int, word: str) -> str:
        return f"FlavorWord::{method}({index}, {json.dumps(word, ensure_ascii=False)})"

    words: list[str] = []
    for index, ability in enumerate(abilities):
        # A channel ability's line already starts with its ability word.
        if ability.flavor_word and not ability.expression(index).startswith(
            "Ability::channel("
        ):
            words.append(said("new", index, ability.flavor_word))
        if ability.later_word is not None:
            method, word = ability.later_word
            words.append(said(method, index, word))
    return words


def same_targets(alternative: str, start: int, middle: int) -> str:
    """The expression `alternative`, whose reader added the instruction's targets, `start` to
    `middle`, a second time from `middle` on, with each named by its first place."""

    def first(match: re.Match[str]) -> str:
        index = int(match[1])
        return f"SpecIx::new({index - middle + start if index >= middle else index})"

    return re.sub(r"SpecIx::new\((\d+)\)", first, alternative)


ON_BATTLEFIELD: Json = {"type": "InZone", "zone": "Battlefield"}


def without_battlefield(value: object) -> object:
    """`value` without the properties that say a counted permanent is on the battlefield."""
    if isinstance(value, dict):
        return {
            key: without_battlefield(part) for key, part in cast(Json, value).items()
        }
    if isinstance(value, list):
        return [
            without_battlefield(part)
            for part in cast(list[object], value)
            if part != ON_BATTLEFIELD
        ]
    return value


def inner_condition(inner: object, instruction: Json, build: Build) -> str | None:
    """Two shapes of an alternative's condition that mean something only beside the
    instruction it replaces, or None:

    - "If it's an Aura" of an ability whose instruction changes its own permanent, which
      Phase writes as `TargetMatchesFilter` though the ability has no target;
    - a condition that Phase writes twice, once for the ability word and once for the
      sentence, where the two counts differ only in naming the battlefield."""
    if not isinstance(inner, dict):
        return None
    found = cast(Json, inner)
    if (
        found.get("type") == "TargetMatchesFilter"
        and not build.targets
        and instruction.get("target") == {"type": "SelfRef"}
        and re.search(r"\bIf it's an? ", build.description)
    ):
        # The permanent is one on the battlefield, so its last known information is not asked.
        plain = {k: v for k, v in found.items() if k != "use_lki" or v is not False}
        return read_condition({**plain, "type": "SourceMatchesFilter"}, build)
    conditions = found.get("conditions")
    if (
        found.get("type") == "And"
        and set(found) == {"type", "conditions"}
        and isinstance(conditions, list)
        and len(conditions) == 2
        and conditions[0] != conditions[1]
        and without_battlefield(conditions[0]) == without_battlefield(conditions[1])
    ):
        return read_condition(copy.deepcopy(conditions[1]), build)
    return None
