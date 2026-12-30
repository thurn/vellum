"""An ability that targets an ability on the stack, as XMage's test player names its target."""

from __future__ import annotations

from types import SimpleNamespace
from typing import Any, cast

import pytest

from vellum_tools.card_facts import Unsupported
from vellum_tools.xmage_commander import queue_opponent_who_targets
from vellum_tools.xmage_retarget import ability_target

CAMERA = "Copier"
SORCERER = "Pinger"


def named(
    target_kind: str,
    stack: list[dict[str, Any]],
    card: str,
    kind: str = "Activated",
    count: int = 1,
) -> str:
    """How `card` is named as the target of the Copier's ability, on top of `stack`."""
    ability = {"kind": kind, "targets": [{"kind": target_kind, "count": count}]}
    exporter = SimpleNamespace(cards=SimpleNamespace(abilities=lambda _: [ability]))
    position = SimpleNamespace(
        stack=[*stack, {"name": CAMERA, "spell": False}], object_name=lambda name: name
    )
    return ability_target(cast(Any, exporter), cast(Any, position), CAMERA, card)


def test_a_targeted_ability_is_named_by_its_source_and_prefix() -> None:
    stack = [{"name": SORCERER, "spell": False}]
    assert named("Ability", stack, SORCERER) == f"{SORCERER}\tstack ability ("
    assert named("Permanent", stack, SORCERER) == SORCERER


def test_a_cast_trigger_is_named_while_its_own_spell_is_on_the_stack() -> None:
    # Strionic Resonator, "Copy target triggered ability you control", aimed at the "when you
    # cast this spell" ability of a creature spell that waits below it.
    stack = [{"name": SORCERER, "spell": True}, {"name": SORCERER, "spell": False}]
    assert named("Ability", stack, SORCERER) == f"{SORCERER}\tstack ability ("
    assert named("SpellOrAbility", stack, SORCERER) == SORCERER


def test_a_spell_with_several_targets_names_spells_abilities_and_permanents() -> None:
    # Katara's Reversal: "Counter up to four target spells and/or abilities. Untap up to four
    # target artifacts and/or creatures."
    stack: list[dict[str, Any]] = [
        {"name": "Shock", "spell": True},
        {"name": SORCERER, "spell": False},
    ]

    def target(card: str) -> str:
        return named("SpellOrAbility", stack, card, kind="Spell", count=4)

    assert target("Shock") == "Shock"
    assert target(SORCERER) == f"{SORCERER}\tstack ability ("
    assert target("Elk") == "Elk"


def test_two_abilities_of_one_source_cannot_be_told_apart() -> None:
    stack = [{"name": SORCERER, "spell": False}] * 2
    with pytest.raises(Unsupported):
        named("Ability", stack, SORCERER)


def test_the_controller_first_names_the_opponent_who_chooses_a_target(
    monkeypatch: pytest.MonkeyPatch,
) -> None:
    # Diaochan, Artful Beauty: "destroy target creature of an opponent's choice".
    monkeypatch.setattr("vellum_tools.xmage_classes.uses", lambda *_: True)
    lines: list[str] = []
    exporter = SimpleNamespace(
        player=lambda seat: ["playerA", "playerB"][seat],
        lines=lines,
        emit=lines.append,
    )
    position = SimpleNamespace(stack=[{"name": "Diaochan", "controller": 0}])
    for chooser in ("playerA", "playerB", "playerB"):
        queue_opponent_who_targets(
            cast(Any, exporter), chooser, cast(Any, position), "Diaochan"
        )
    # The controller's own target names no one, and one opponent is named only once in a row.
    assert lines == ["addTarget(playerA, playerB);"]
