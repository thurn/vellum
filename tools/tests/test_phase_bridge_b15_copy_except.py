"""The changes of a copy's "except" clause, read from real Phase JSON."""

import copy
import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import card_store, draft, render_diff
from vellum_tools.phase_draft import registry
from vellum_tools.phase_draft.bridge import b15_copy_except

Json = card_store.Json
FIXTURE: Path = Path(__file__).parent / "fixtures" / "phase-bridge-b15-copy-except.json"
CARDS: dict[str, Json] = json.loads(FIXTURE.read_text(encoding="utf-8"))


def candidates(entry: Json) -> draft.PhaseCandidates:
    name = cast(str, entry["name"])
    context = render_diff.context_of(name, [name], False)
    oracle = render_diff.Face(name, cast(str, entry["oracle_text"]), False)
    return draft.phase_candidates(entry, oracle, context, set(), lambda: [], name)


@pytest.mark.parametrize(
    ("card", "changes"),
    (
        ("copy artifact", "CopyChange::AddCardTypes(Types::ENCHANTMENT)"),
        ("phyrexian metamorph", "CopyChange::AddCardTypes(Types::ARTIFACT)"),
        (
            "applied geometry",
            "CopyChange::PowerToughness(0, 0), "
            "CopyChange::AddSubtype(Subtype::Fractal), "
            "CopyChange::AddCardTypes(Types::CREATURE)",
        ),
        (
            "reg barclay, fidgety fantasist",
            "CopyChange::WithoutSupertypes(Supertypes::LEGENDARY), "
            "CopyChange::AddSubtype(Subtype::Illusion), "
            "CopyChange::AddCardTypes(Types::ARTIFACT), "
            "CopyChange::AddKeywords(Keywords::HASTE)",
        ),
        ("mercurial pretender", "CopyChange::Has(GrantIx::new(0))"),
    ),
)
def test_changes(card: str, changes: str) -> None:
    drafted = candidates(CARDS[card])
    assert drafted.rejected == ()
    assert drafted.build.excepts == [f"CopyException(&[{changes}])"]


def test_quoted_ability_is_listed_in_the_grants() -> None:
    drafted = candidates(CARDS["mercurial pretender"])
    assert drafted.build.grants == [
        'Ability::activated(Cost::mana(mana("{2}{U}{U}")))'
        ".effect(&return_to_hand(this()))"
    ]


@pytest.mark.parametrize(
    ("card", "changes"),
    (
        ("cryptoplasm", ""),
        (
            "lazav, the multifarious",
            'CopyChange::Name("Lazav, the Multifarious"), '
            "CopyChange::WithSupertypes(Supertypes::LEGENDARY), ",
        ),
    ),
)
def test_this_ability_is_listed_in_the_grants(card: str, changes: str) -> None:
    drafted = candidates(CARDS[card])
    assert drafted.rejected == ()
    abilities = [candidate.ability for candidate in drafted.abilities]
    registry.finished_face({}, abilities, drafted.build)
    assert drafted.build.excepts == [
        f"CopyException(&[{changes}CopyChange::Has(GrantIx::new(0))])"
    ]
    assert drafted.build.grants == [
        text
        for at, ability in enumerate(abilities)
        if "ExceptIx::new(0)" in (text := ability.expression(at))
    ]


@pytest.mark.parametrize(
    ("card", "path", "kind"),
    (
        ("copy artifact", "core_type", "AddType"),
        ("cryptoplasm", "type", "NoSuchKind"),
    ),
)
def test_refuses_a_neighbouring_change(card: str, path: str, kind: str) -> None:
    text = json.dumps(CARDS[card])
    old = {"core_type": '"Enchantment"', "type": '"RetainPrintedTriggerFromSource"'}
    changed = copy.deepcopy(json.loads(text.replace(old[path], '"NoSuchKind"')))
    drafted = candidates(changed)
    assert [clause.node_kind for clause in drafted.rejected] == [
        f"{b15_copy_except.COPY}:{kind}"
    ]
