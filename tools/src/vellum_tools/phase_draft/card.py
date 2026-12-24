"""A card's own fields: modes, additional costs and casting options or restrictions.

Each field is read through `CARD_FIELDS`, under the key `keys` gives it, and returns the
abilities the field adds, each with the Oracle text it covers. A reader may instead add
to the face through `Build` (`casting`, `additional`) and return no ability, listing the
Oracle line it says in `Build.face_lines`.

Modal spells. Phase writes a modal spell as one `Spell` ability per mode, with no
description, and a card-level `modal` object: `min_choices`, `max_choices`, `mode_count`,
`mode_descriptions` and `allow_repeat_modes`. `draft.phase_candidates` hands the `modal`
object over with the mode abilities added as `modes`. A fixed count ("Choose one —",
"Choose two —", "Choose three. You may choose the same mode more than once.") is read
here as `Ability::modal(&Modal::choose(..))` with `ModeCount::exactly(n)`; a range is the key
`modal`, which a bridge module reads.

Additional costs ("As an additional cost to cast this spell, ..."). Phase's
`additional_cost` is `{type, data}`. A `Required` cost is the face's
`.additional_cost(&[CostPart])`, and a `Choice` between costs is one
`CostPart::OneOf(&[Cost])`. An `Optional` cost is keyed by its data's type: Phase gives
one for a kicker, gift or casualty keyword, which its keyword reader has already made a
`CastingOption`, so the copy adds nothing. Any other optional cost is rejected here.

Casting options. `casting_options` holds one node per option, keyed by its `kind`. An
`AlternativeCost` ("You may pay {1}{B} rather than pay this spell's mana cost") and a
`CastWithoutManaCost` are `CastingOption::alternative` or, with a condition,
`alternative_if`.
"""

from __future__ import annotations

import re
from typing import cast

from .amounts import condition
from .build import Ability, Build
from .compose import ability
from .costs import cost, cost_parts, mana_cost
from .node import Json, Node, Unsupported, items, number
from .registry import CARD_FIELDS

__all__ = [
    "CARD_FIELDS",
    "FIELDS",
    "additional_cost",
    "casting_options",
    "casting_restrictions",
    "keys",
    "modal",
    "modes",
    "read",
]

# The card-level fields `draft.phase_candidates` reads, in order.
FIELDS = (
    "non_ability_text",
    "parse_warnings",
    "additional_cost",
    "modal",
    "casting_restrictions",
    "casting_options",
    "strive_cost",
    "solve_condition",
    "deck_copy_limit",
)

# The most modes one casting picks (`ModePicks::MAX_PICKS`) and the most a spell has
# (`ModePicks::MAX_MODES`).
MAX_PICKS = 4
MAX_MODES = 8
COUNTS = {1: "one", 2: "two", 3: "three", 4: "four"}
REPEAT = "You may choose the same mode more than once."
ADDITIONAL = "As an additional cost to cast this spell, "
NONE = "ManaCost::NONE"
# The name before a mode's instructions.
LABEL: re.Pattern[str] = re.compile(r"(?P<name>[A-Z][A-Za-z0-9',!. -]*?) — (?=[A-Z])")


def keys(field: str, value: object) -> list[str]:
    """The `CARD_FIELDS` keys a field's value needs: `casting_options:<kind>` for each
    casting option, `modal:exact` for a fixed count of modes, `additional_cost:<type>`
    (and `:<data type>` for an optional cost), otherwise the field's name."""
    if field == "casting_options" and isinstance(value, list):
        return [
            f"casting_options:{Node(option, 'casting_options').fields.get('kind')}"
            for option in items(value)
        ]
    if field == "modal" and isinstance(value, dict):
        modal = cast(Json, value)
        if modal.get("min_choices") == modal.get("max_choices"):
            return ["modal:exact"]
    if field == "additional_cost" and isinstance(value, dict):
        kind = cast(Json, value).get("type")
        if kind == "Optional":
            data = cast(Json, value).get("data")
            tag = cast(Json, data).get("type") if isinstance(data, dict) else None
            return [f"additional_cost:Optional:{tag}"]
        return [f"additional_cost:{kind}"]
    return [field]


def read(field: str, value: object, build: Build) -> list[tuple[str, Ability]]:
    """The abilities a card-level field adds, with the Oracle text of each."""
    if field == "casting_options":
        return casting_options(value, build)
    [key] = keys(field, value)
    return CARD_FIELDS.reader(key)(value, build)


def modal(value: object, build: Build) -> list[tuple[str, Ability]]:
    return read("modal", value, build)


def additional_cost(value: object, build: Build) -> list[tuple[str, Ability]]:
    return read("additional_cost", value, build)


def casting_restrictions(value: object, build: Build) -> list[tuple[str, Ability]]:
    return read("casting_restrictions", value, build)


def casting_options(value: object, build: Build) -> list[tuple[str, Ability]]:
    result: list[tuple[str, Ability]] = []
    for option, key in zip(items(value), keys("casting_options", value), strict=True):
        result.extend(CARD_FIELDS.reader(key)(option, build))
    return result


def modes(
    texts: list[str], raws: list[object], build: Build, head: str = "Ability::spell()"
) -> list[str]:
    """The `Mode::new(..)` expression of each mode, given its Oracle text (without the
    bullet) and its Phase `Spell` ability. Each mode has its own targets. A mode's name
    ("Sell Contraband — ") is its label. `head` is the builder of the ability the modes
    belong to, which a mode may add nothing to."""
    if len(texts) != len(raws):
        raise Unsupported(
            "modal: the modes are not one spell ability each", "modal.modes"
        )
    drafted: list[str] = []
    for text, raw in zip(texts, raws, strict=True):
        if f"• {text}" not in build.oracle_lines:
            raise Unsupported(f"modal: no Oracle line for mode {text!r}", "modal.modes")
        label = LABEL.match(text)
        said = text[label.end() :] if label else text
        build.new_ability()
        build.description = said
        if head != "Ability::spell()" and isinstance(raw, dict):
            # Compared with the targets the mode's words name.
            raw = {**cast(Json, raw), "description": said}
        mode = ability(raw, build, "" if head == "Ability::spell()" else head)
        if mode.builder != head or not mode.effects:
            raise Unsupported(
                f"modal: mode {text!r} is not a spell effect", "modal.modes"
            )
        named = f'.costed(ManaCost::NONE, Some("{label["name"]}"))' if label else ""
        drafted.append(
            f"Mode::new(&{mode.effect_expression()}, &[{', '.join(mode.targets)}]){named}"
        )
    build.description = ""
    build.new_ability()
    return drafted


def exact(value: object, build: Build) -> list[tuple[str, Ability]]:
    """A modal spell that chooses a fixed number of its modes."""
    node = Node(value, "modal")
    least = node.take("min_choices")
    most = node.take("max_choices")
    count = node.take("mode_count")
    descriptions = node.take("mode_descriptions")
    repeat = node.take("allow_repeat_modes")
    raws = node.take("modes")
    node.finish()
    picks = number(least, 1)
    if most != picks or not isinstance(count, int) or not isinstance(repeat, bool):
        raise Unsupported(f"modal: unsupported count {least!r} of {count!r}", "modal")
    if picks > MAX_PICKS:
        raise Unsupported(
            f"modal: {picks} picks is more than a casting holds", "modal:max_choices>4"
        )
    if count > MAX_MODES or (not repeat and picks >= count):
        raise Unsupported(f"modal: {picks} of {count} modes", "modal:mode_count")
    heading = (
        f"Choose {COUNTS[picks]}. {REPEAT}" if repeat else f"Choose {COUNTS[picks]} —"
    )
    # A heading that goes on ("Choose one. If you ..., choose both instead.") is a
    # conditional extra pick, which `Modal.extra` would say: the exact line is required.
    if heading not in build.oracle_lines:
        raise Unsupported(f"modal: Oracle text does not say {heading!r}", "modal:exact")
    texts = [str(text) for text in items(descriptions)]
    if len(texts) != count:
        raise Unsupported("modal: a mode has no description", "modal.modes")
    drafted = modes(texts, items(raws) if isinstance(raws, list) else [], build)
    bullets = f"&[{', '.join(drafted)}]"
    modal = (
        f"Modal::choose_one({bullets})"
        if picks == 1
        else f"Modal::choose(ModeCount::exactly({picks}), {bullets})"
    )
    if repeat:
        modal += ".repeating()"
    expression = f"Ability::modal(&{modal})"
    text = "\n".join([heading, *(f"• {text}" for text in texts)])
    return [(text, Ability(expression))]


def additional_line(build: Build) -> str:
    """The face's one "As an additional cost to cast this spell, ..." line."""
    lines = [line for line in build.oracle_lines if line.startswith(ADDITIONAL)]
    if len(lines) != 1:
        raise Unsupported(
            "additional_cost: not one Oracle line for it", "card.additional_cost.line"
        )
    return lines[0]


def parts_of(value: object, build: Build) -> list[str]:
    """The `CostPart`s of a cost that has no mana in it."""
    mana, parts = cost_parts(value, build)
    if mana != NONE or not parts:
        raise Unsupported(
            "additional_cost: a mana payment is not a cost part",
            "card.additional_cost.data:Mana",
        )
    return parts


def required(value: object, build: Build) -> list[tuple[str, Ability]]:
    """ "As an additional cost to cast this spell, sacrifice a creature." """
    node = Node(value, "card.additional_cost")
    node.expect("type", "Required", required=True)
    data = node.take("data")
    node.finish()
    line = additional_line(build)
    build.additional.extend(parts_of(data, build))
    build.face_lines.append(line)
    return []


def choice(value: object, build: Build) -> list[tuple[str, Ability]]:
    """ "As an additional cost to cast this spell, pay {4} or sacrifice an artifact." """
    node = Node(value, "card.additional_cost")
    node.expect("type", "Choice", required=True)
    options = items(node.take("data"))
    node.finish()
    line = additional_line(build)
    if len(options) < 2 or " or " not in line:
        raise Unsupported(
            "additional_cost: a choice of fewer than two costs",
            "card.additional_cost.data",
        )
    costs = [cost(option, build) for option in options]
    build.additional.append(f"CostPart::OneOf(&[{', '.join(costs)}])")
    build.face_lines.append(line)
    return []


def optional_data(value: object) -> Node:
    node = Node(value, "card.additional_cost")
    node.expect("type", "Optional", required=True)
    data = Node(node.take("data"), "card.additional_cost.data")
    node.finish()
    data.take("type")
    return data


def optional_mana(value: object, build: Build) -> list[tuple[str, Ability]]:
    """Phase's copy of a kicker or buyback cost, or the {0} of a gift, which the keyword's reader
    has already read."""
    data = optional_data(value)
    mana = mana_cost(data.take("cost"))
    data.finish()
    kicker = f"CastingOption::Kicker {{ cost: {mana}, "
    gift = mana == NONE and "CastingOption::Gift" in build.casting
    copied = any(
        f"CastingOption::{name}({mana})" in build.casting
        for name in ("Buyback", "Offspring")
    )
    if (
        not gift
        and not copied
        and not any(option.startswith(kicker) for option in build.casting)
    ):
        raise Unsupported(
            "additional_cost: an optional cost no keyword pays",
            "card.additional_cost.data:Mana",
        )
    return []


def optional_sacrifice(value: object, build: Build) -> list[tuple[str, Ability]]:
    """Phase's copy of casualty N: "sacrifice a creature with power N or greater"."""
    data = optional_data(value)
    target = data.take("target")
    data.expect("count", 1, required=True)
    data.finish()
    for option in build.casting:
        if option.startswith("CastingOption::Casualty("):
            n = int(option.removeprefix("CastingOption::Casualty(").removesuffix(")"))
            power = {"type": "PowerGE", "value": {"type": "Fixed", "value": n}}
            if target == {
                "type": "Typed",
                "type_filters": ["Creature"],
                "controller": None,
                "properties": [power],
            }:
                return []
    raise Unsupported(
        "additional_cost: an optional sacrifice no keyword pays",
        "card.additional_cost.data:Sacrifice",
    )


def alternative(option: object, build: Build) -> list[tuple[str, Ability]]:
    """ "You may pay {cost} rather than pay this spell's mana cost", or "you may cast
    this spell without paying its mana cost", after an "If ..." condition or with
    none."""
    node = Node(option, "casting_options")
    kind = node.take("kind")
    paid = node.take("cost")
    test = node.take("condition")
    node.finish()
    phrase = (
        "without paying its mana cost"
        if kind == "CastWithoutManaCost"
        else "rather than pay this spell's mana cost"
    )
    lines = [
        line
        for line in build.oracle_lines
        if phrase in line and line not in build.face_lines
    ]
    if len(lines) != 1:
        raise Unsupported(
            f"casting option: not one Oracle line says {phrase!r}",
            f"casting_options:{kind}.line",
        )
    [line] = lines
    # Phase drops some conditions (Ravenous Trap's): a line with a condition needs one.
    if test is None and (not line.startswith("You may ") or " if " in line):
        raise Unsupported(
            "casting option: the Oracle text has a condition Phase dropped",
            f"casting_options:{kind}.condition",
        )
    if test is not None and not line.startswith("If "):
        raise Unsupported(
            "casting option: a condition not said before the option",
            f"casting_options:{kind}.condition",
        )
    mana, parts = (NONE, []) if paid is None else cost_parts(paid, build)
    if kind == "CastWithoutManaCost" and paid is not None:
        raise Unsupported(
            "casting option: a cost on a free cast", f"casting_options:{kind}.cost"
        )
    listed = f"&[{', '.join(parts)}]"
    build.casting.append(
        f"CastingOption::alternative({mana}, {listed})"
        if test is None
        else f"CastingOption::alternative_if(&{condition(test, build)}, {mana}, {listed})"
    )
    build.face_lines.append(line)
    return []


for _key, _reader in (
    ("modal:exact", exact),
    ("additional_cost:Required", required),
    ("additional_cost:Choice", choice),
    ("additional_cost:Optional:Mana", optional_mana),
    ("additional_cost:Optional:Sacrifice", optional_sacrifice),
    ("casting_options:AlternativeCost", alternative),
    ("casting_options:CastWithoutManaCost", alternative),
):
    CARD_FIELDS.register(_key, _reader)
