"""The readers of an ability's own fields (`registry.ABILITY_FIELDS`), and the node kinds of
the fields and shapes that no reader takes.

The fields are put on small abilities here, with a reader made for the test, so that these
tests hold whichever fields the bridge modules register."""

import copy
from collections.abc import Iterator

import pytest

from vellum_tools.phase_draft import Ability, Build, Link, Unsupported, ability
from vellum_tools.phase_draft.registry import (
    ABILITY_FIELDS,
    AbilityFieldReader,
    Wrapper,
)

Json = dict[str, object]
ENTERS = "Ability::triggered(&Trigger::ENTERS)"


def draw(count: object = 1, **fields: object) -> Json:
    amount = {"type": "Fixed", "value": count}
    return {"kind": "Spell", "effect": {"type": "Draw", "count": amount}, **fields}


@pytest.fixture
def readers() -> Iterator[dict[str, AbilityFieldReader]]:
    """`ABILITY_FIELDS`' readers, empty for the test and put back after it."""
    saved = dict(ABILITY_FIELDS.readers)
    ABILITY_FIELDS.readers.clear()
    yield ABILITY_FIELDS.readers
    ABILITY_FIELDS.readers.clear()
    ABILITY_FIELDS.readers.update(saved)


def named(name: str, links: list[Link] | None = None) -> AbilityFieldReader:
    def read(value: object, build: Build, link: Link) -> Wrapper:
        if links is not None:
            links.append(link)
        return lambda expression: f"{name}({value}, &{expression})"

    return read


def refused(value: Json) -> str:
    with pytest.raises(Unsupported) as raised:
        ability(value, Build())
    return raised.value.node_kind


def test_a_wrapper_goes_around_a_triggers_instruction(
    readers: dict[str, AbilityFieldReader],
) -> None:
    ABILITY_FIELDS.register("unless_pay", named("unless"))
    drafted = ability(draw(unless_pay=1), Build(), ENTERS)
    assert drafted.expression() == "when_enters(&unless(1, &draw(you(), 1)))"


def test_a_wrapper_goes_around_an_activated_abilitys_instruction(
    readers: dict[str, AbilityFieldReader],
) -> None:
    ABILITY_FIELDS.register("unless_pay", named("unless"))
    value = {**draw(unless_pay=1), "kind": "Activated", "cost": {"type": "Tap"}}
    assert ability(value, Build()).expression() == (
        "Ability::activated(Cost::TAP).effect(&unless(1, &draw(you(), 1)))"
    )


def test_a_wrapper_goes_around_only_its_own_link(
    readers: dict[str, AbilityFieldReader],
) -> None:
    links: list[Link] = []
    ABILITY_FIELDS.register("unless_pay", named("unless", links))
    last = draw(3)
    later = draw(2, unless_pay=1, sub_ability=last)
    drafted = ability(draw(1, sub_ability=later), Build())
    assert drafted.effects == (
        "draw(you(), 1)",
        "unless(1, &draw(you(), 2))",
        "draw(you(), 3)",
    )
    assert links == [Link(later, "Spell", True, "", "Draw", last)]


def test_wrappers_apply_in_one_order_inside_you_may(
    readers: dict[str, AbilityFieldReader],
) -> None:
    """The order of the fields in the node and of the registrations change nothing."""
    ABILITY_FIELDS.register("repeat_for", named("repeat"))
    ABILITY_FIELDS.register("unless_pay", named("unless"))
    value = draw(
        repeat_for=2, unless_pay=1, optional=True, description="You may draw a card."
    )
    assert ability(value, Build()).effects == (
        "may(you(), &repeat(2, &unless(1, &draw(you(), 1))))",
    )


def test_a_reader_that_changes_nothing_leaves_the_instruction(
    readers: dict[str, AbilityFieldReader],
) -> None:
    ABILITY_FIELDS.register("unless_pay", lambda value, build, link: None)
    assert ability(draw(unless_pay=1), Build()) == Ability(
        "Ability::spell()", ("draw(you(), 1)",)
    )


def test_a_field_with_its_unset_value_has_no_reader_called(
    readers: dict[str, AbilityFieldReader],
) -> None:
    ABILITY_FIELDS.register("forward_result", named("forward"))
    ABILITY_FIELDS.register("unless_pay", named("unless"))
    unset = draw(forward_result=False, target_prompt=None, unless_pay=None)
    assert ability(unset, Build()).effects == ("draw(you(), 1)",)
    given = draw(forward_result=True)
    assert ability(given, Build()).effects == ("forward(True, &draw(you(), 1))",)


@pytest.mark.parametrize(
    "field", ["unless_pay", "forward_result", "target_prompt", "not_a_phase_field"]
)
def test_a_field_without_a_reader_names_itself(
    readers: dict[str, AbilityFieldReader], field: str
) -> None:
    assert refused(draw(**{field: 1})) == f"ability.{field}"


GREEN: Json = {"type": "Fixed", "colors": ["Green"]}
FOREST: Json = {
    "kind": "Activated",
    "cost": {"type": "Tap"},
    "effect": {"type": "Mana", "produced": GREEN},
}


def test_a_wrapper_on_a_mana_ability_is_rejected(
    readers: dict[str, AbilityFieldReader],
) -> None:
    """A mana ability is one expression with its cost, so nothing can go around its
    instruction, and dropping the wrapper would draft another card."""
    ABILITY_FIELDS.register("unless_pay", named("unless"))
    assert refused({**FOREST, "unless_pay": 1}) == "ability.unless_pay@Mana"


@pytest.mark.parametrize(
    ("fields", "kind"),
    [
        (
            {"sub_ability": {**draw(), "kind": "Activated"}},
            "ability.sub_ability@Mana",
        ),
        ({"duration": "UntilEndOfTurn"}, "ability.duration@Mana"),
        ({"sorcery_speed": True}, "ability.sorcery_speed@Mana"),
        ({"optional": True}, "ability.optional@Mana"),
        (
            {"effect": {"type": "Mana", "produced": GREEN, "restrictions": []}},
            "effect.restrictions",
        ),
        (
            {"effect": {"type": "Mana", "produced": {**GREEN, "colors": []}}},
            "mana_produced.colors",
        ),
    ],
)
def test_a_mana_ability_names_what_it_cannot_say(fields: Json, kind: str) -> None:
    value = copy.deepcopy(FOREST)
    assert ability(value, Build()).expression() == (
        "Ability::tap_for_mana(ManaSet::one(ManaColor::Green))"
    )
    assert refused({**value, **fields}) == kind


@pytest.mark.parametrize(
    ("fields", "kind"),
    [
        ({"player_scope": {"type": "AllExcept"}}, "ability.player_scope:AllExcept"),
        ({"player_scope": {"type": "All"}}, "ability.player_scope@wording"),
        ({"multi_target": {"min": 1, "max": 3}}, "ability.multi_target@target"),
        ({"multi_target": {"min": 0, "max": 2}}, "ability.multi_target@target"),
        (
            {"multi_target": {"min": 0, "max": 2}, "optional_targeting": True},
            "ability.optional_targeting@range",
        ),
        (
            {"sub_ability": draw(multi_target={"min": 0, "max": 1})},
            "ability.multi_target@target",
        ),
        ({"cost": {"type": "Tap"}}, "ability.kind:Spell"),
    ],
)
def test_a_rejected_count_or_scope_has_a_node_kind(fields: Json, kind: str) -> None:
    assert refused(draw(**fields)) == kind
