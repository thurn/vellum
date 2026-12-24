"""Phase's `modal` on a triggered or activated ability: "At the beginning of your end step,
choose one —".

Phase writes the ability with a `GenericEffect` that does nothing, a `modal` object
(`min_choices`, `max_choices`, `mode_count`, `mode_descriptions`, `allow_repeat_modes`,
`chooser`) and `mode_abilities`, one per mode. A triggered ability drafts to
`Ability::triggered(..).choosing(&Modal::..)` and an activated one to
`Ability::activated_modal(cost, &Modal::..)`. `shapes.card` has already dropped a chooser
that is the controller and written `mode_descriptions` as the Oracle text does.

The ability is read only where the Oracle text agrees with the data: a header that says the
same count of modes, after the trigger's own words, followed by one "•" line for each mode,
in order. The header and those lines are the text the draft is matched by (`Build.said`).
"""

from __future__ import annotations

from ..amounts import cost_facts
from ..build import Ability, Build
from ..card import COUNTS, MAX_PICKS, modes, number
from ..costs import cost
from ..modal_words import header, paragraph
from ..node import Json, Node, Unsupported, items
from ..registry import MODAL_ABILITIES
from . import b14_words

# The placeholder Phase writes as the effect of a modal ability.
NOTHING: Json = {
    "type": "GenericEffect",
    "static_abilities": [],
    "duration": None,
    "target": None,
}
UNCHOSEN = [{"type": "NoRepeatThisGame"}]
UNCHOSEN_THIS_TURN = [{"type": "NoRepeatThisTurn"}]


def modal_ability(value: Json, build: Build, trigger: str) -> Ability:
    node = Node(value, "modal")
    kind = node.take("kind")
    activation = node.take("cost")
    modal = Node(node.take("modal"), "modal")
    raws = node.take("mode_abilities")
    descriptions = modal.take("mode_descriptions")
    if not isinstance(descriptions, list) or not isinstance(raws, list):
        raise Unsupported("modal: a mode has no description", "modal.modes")
    texts = [str(text) for text in items(descriptions)]
    if kind != ("Spell" if trigger else "Activated"):
        raise Unsupported(f"modal: unsupported kind {kind!r}", "modal.kind")
    words_of = build.description if trigger else None
    found = header(build.oracle_lines, texts, words_of) or b14_words.mode_header(
        build.oracle_lines, texts, words_of, build.card_name
    )
    if found is None:
        raise Unsupported(
            "modal: no one Oracle header and lines for the modes", "modal.header"
        )
    heading, choice = found
    texts = b14_words.mode_texts(build.oracle_lines, heading, texts)
    build.said = paragraph(heading, texts)

    node.expect("effect", NOTHING, required=True)
    for key in ("sub_ability", "duration", "description", "target_prompt", "condition"):
        node.expect(key, None)
    for key in ("optional", "optional_targeting", "forward_result", "sorcery_speed"):
        node.expect(key, False)
    node.finish()

    least = modal.take("min_choices")
    most = modal.take("max_choices")
    count = modal.take("mode_count")
    repeat = modal.take("allow_repeat_modes")
    constraints = modal.take("constraints")
    modal.finish()
    if repeat is not False:
        raise Unsupported("modal: a repeated mode", "modal.allow_repeat_modes")
    if count != len(texts):
        raise Unsupported("modal: a mode has no description", "modal.modes")
    words, picks = mode_count(least, most, len(texts), constraints)
    if choice.lower() != words.lower():
        raise Unsupported(
            f"modal: the Oracle text says {choice!r}, not {words!r}", "modal.header"
        )

    # A mode of a triggered ability is read as part of it; one of an activated ability, which
    # Phase calls "Activated", as a spell ability is.
    head = trigger or "Ability::spell()"
    drafted = modes(texts, [spell(raw) for raw in raws], build, head)
    listed = f"&[{', '.join(drafted)}]"
    expression = (
        f"Modal::choose_one({listed})"
        if not picks
        else f"Modal::choose({picks}, {listed})"
    )
    if trigger:
        return Ability(f"{trigger}.choosing(&{expression})")
    build.cost_types, build.cost_has_x = cost_facts(activation)
    builder = f"Ability::activated_modal({cost(activation, build)}, &{expression})"
    return Ability(build.graveyard_zone(builder, kind, ""))


def spell(raw: object) -> object:
    """A mode's ability, with the kind of a spell's."""
    if isinstance(raw, dict) and raw.get("kind") == "Activated":
        if raw.get("cost") is None:
            return {**raw, "kind": "Spell"}
    return raw


def mode_count(
    least: object, most: object, count: int, constraints: object
) -> tuple[str, str]:
    """The words that say how many of `count` modes are chosen, and the `ModeCount`, which
    is empty for one."""
    if constraints == UNCHOSEN and number(least, 1) == 1 and most == 1:
        return "Choose one that hasn't been chosen —", "ModeCount::ONE_UNCHOSEN"
    if constraints == UNCHOSEN_THIS_TURN and number(least, 1) == 1 and most == 1:
        words = "Choose one that hasn't been chosen this turn —"
        return words, "ModeCount::ONE_UNCHOSEN_THIS_TURN"
    if constraints not in (None, []):
        raise Unsupported("modal: unsupported constraints", "modal.constraints")
    if not isinstance(least, int) or not isinstance(most, int):
        raise Unsupported(f"modal: unsupported range {least!r} to {most!r}", "modal")
    if most > MAX_PICKS:
        raise Unsupported(
            f"modal: {most} modes is more than a casting holds", "modal:max_choices>4"
        )
    if least == most and 1 <= most < count:
        picks = "" if most == 1 else f"ModeCount::exactly({most})"
        return f"Choose {COUNTS[most]} —", picks
    if least == 1 and most == count and count > 1:
        wider = "both" if count == 2 else "more"
        return f"Choose one or {wider} —", f"ModeCount::range(1, {count})"
    raise Unsupported(f"modal: unsupported range {least!r} to {most!r}", "modal:range")


MODAL_ABILITIES.register("modal", modal_ability)
