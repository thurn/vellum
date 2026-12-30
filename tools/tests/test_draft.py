"""Drafts cover Oracle clauses in order and can borrow a rendered ability."""

import json
from pathlib import Path
from typing import cast

import pytest

from vellum_tools import (
    card,
    card_files,
    card_header,
    card_store,
    draft,
    phase_draft,
    render_diff,
)
from vellum_tools.card_ingest import marker


def record(name: str, text: str, *, type_line: str = "Instant") -> card_store.Json:
    return {
        "name": name,
        "layout": "normal",
        "faces": [{"name": name, "type_line": type_line, "oracle_text": text}],
    }


def opt() -> card_store.Json:
    fixture = Path(__file__).parent / "fixtures" / "phase-draft.json"
    return cast(card_store.Json, json.loads(fixture.read_text())["opt"])


def test_phase_spell_clauses_render_as_one_spell_ability() -> None:
    proposal = draft.compose(record("Opt", "Scry 1.\nDraw a card."), opt(), tuple)
    assert proposal.complete
    assert (
        "Ability::spell().effect(&sequence(&[scry(you(), 1), draw(you(), 1)]))"
        in proposal.expression
    )


def test_one_spell_clause_can_come_from_a_matching_rendered_ability() -> None:
    phase = opt()
    phase["abilities"] = cast(list[object], phase["abilities"])[:1]
    cantrip = draft.Candidate(
        "Draw a card.", phase_draft.Ability(draft.SPELL, ("draw(you(), 1)",)), "Wisps"
    )
    proposal = draft.compose(
        record("Opt", "Scry 1. Draw a card."), phase, lambda: (cantrip,)
    )
    assert proposal.complete
    assert "sequence(&[scry(you(), 1), draw(you(), 1)])" in proposal.expression


def test_fallback_excludes_the_card_being_drafted() -> None:
    self_match = draft.Candidate(
        "Draw a card.", phase_draft.Ability(draft.SPELL, ("draw(you(), 1)",)), "Opt"
    )
    proposal = draft.compose(record("Opt", "Draw a card."), None, lambda: (self_match,))
    assert not proposal.complete
    assert tuple(c.text for c in proposal.unresolved) == ("draw a card.",)


def test_outdated_oracle_text_cannot_supply_a_draft() -> None:
    proposal = draft.compose(record("Opt", "Scry 2.\nDraw a card."), opt(), tuple)
    assert not proposal.expression
    assert "Oracle texts differ" in proposal.source_note


@pytest.mark.parametrize(
    ("first_ability", "matches"),
    [
        ("+2: Draw a card.", True),
        ("+3: Draw a card.", False),
        ("+2: Draw two cards.", False),
    ],
    ids=["equivalent-prefixes", "changed-cost", "changed-effect"],
)
def test_phase_loyalty_cost_brackets(first_ability: str, matches: bool) -> None:
    abilities = [
        {
            "kind": "Spell" if amount is None else "Activated",
            "description": description,
            "cost": (
                {"type": "Loyalty", "amount": amount} if amount is not None else None
            ),
            "effect": {"type": "Unimplemented"},
        }
        for description, amount in (
            ("[+2]: Draw a card.", 2),
            ("[−X]: Draw X cards.", None),
            ("[0]: Scry 1.", 0),
            ("[−10]: Draw ten cards.", -10),
        )
    ]
    phase: card_store.Json = {
        "oracle_text": "\n".join(str(ability["description"]) for ability in abilities),
        "abilities": abilities,
    }
    oracle = f"{first_ability}\n−X: Draw X cards.\n0: Scry 1.\n−10: Draw ten cards."
    proposal = draft.compose(
        record("Example", oracle, type_line="Planeswalker"), phase, tuple
    )
    if matches:
        assert not proposal.source_note
        assert tuple(clause.node_kind for clause in proposal.unresolved) == ("",) * 4
        assert "unsupported Unimplemented" in proposal.unresolved[1].reason
    else:
        assert "Oracle texts differ" in proposal.source_note
        assert all(not clause.node_kind for clause in proposal.unresolved)


def test_portable_spells_keep_their_target_expression() -> None:
    source = """
use crate::prelude::*;

pub static CARD: CardDef = Printed::Counterspell
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])
    .card();
"""
    translated = draft.portable_ability(source, spell=True)
    assert translated == phase_draft.Ability(
        draft.SPELL, ("counter(target())",), ("TargetSpec::spell()",)
    )
    local = source.replace("counter(target())", "LOCAL_EFFECT")
    assert draft.portable_ability(local, spell=True) is None


def test_portable_ability_rejects_trailing_wordings_and_flavor_words() -> None:
    source = """
use crate::prelude::*;

pub static CARD: CardDef = Printed::TajuruStalwart
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Paid(PaidAmount::ColorsSpent),
    ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
"""
    assert draft.portable_ability(source, spell=False) is None


def test_render_status_marks_each_sentence_and_highlights_missing_words() -> None:
    output = draft.render_status(
        record("Opt", "Scry 1.\nDraw a card."),
        [("Opt", [render_diff.Face("Opt", "Scry 1.\nDraw two cards.")])],
    )
    assert "Match · scry 1." in output
    assert "Diff · draw [-a card-] {+two cards+}" in output


def test_unread_casting_cost_leaves_a_draft_for_manual_review() -> None:
    phase = opt()
    phase["additional_cost"] = {"type": "Required"}
    proposal = draft.compose(record("Opt", "Scry 1.\nDraw a card."), phase, tuple)
    assert proposal.expression
    assert not proposal.complete
    assert any(
        issue.node_kind == "card.additional_cost.line" for issue in proposal.unresolved
    )


def test_definition_emits_face_and_card_parts() -> None:
    build = draft.Build(
        casting=['CastingOption::Offspring(mana("{4}"))'],
        excepts=["CopyException::ONE_ONE"],
        creating=["&FOOD"],
        flags=["Keywords::REACH"],
        uses={"use crate::tokens::FOOD;"},
        statics=["static LOCAL: Filter = Filter::Any;"],
        grants=["Ability::saddle(1)"],
    )
    assert draft.preamble(build) == (
        "use crate::tokens::FOOD;\nstatic LOCAL: Filter = Filter::Any;\n"
    )
    assert draft.definition(
        record("Example", "", type_line="Creature"),
        [draft.Ability("Ability::offspring()")],
        ["FLYING"],
        build,
    ) == (
        "Printed::Example.keywords(Keywords::FLYING.union(Keywords::REACH))"
        '.abilities(&[\n    Ability::offspring(),\n]).casting(&[CastingOption::Offspring(mana("{4}"))])'
        ".excepts(&[CopyException::ONE_ONE]).grants(&[Ability::saddle(1)]).card().creating(&[&FOOD])"
    )


def test_keyword_expansion_must_match_a_phase_node() -> None:
    phase = opt()
    oracle = "Casualty 1\nScry 1.\nDraw a card."
    phase["oracle_text"] = oracle
    phase["keywords"] = [{"Casualty": 1}]
    proposal = draft.compose(record("Opt", oracle), phase, tuple)
    assert not proposal.complete
    assert tuple(issue.node_kind for issue in proposal.unresolved) == (
        "keyword:Casualty.expansion",
    )


def test_spell_ability_can_be_drafted_alongside_miracle() -> None:
    phase = opt()
    oracle = "Scry 1.\nDraw a card.\nMiracle {0}"
    phase["oracle_text"] = oracle
    phase["keywords"] = [{"Miracle": {"type": "Cost", "shards": [], "generic": 0}}]
    proposal = draft.compose(record("Opt", oracle), phase, tuple)
    assert proposal.complete
    assert "Ability::spell().effect(&sequence(&[scry(you(), 1), draw(you(), 1)]))" in (
        proposal.expression
    )
    assert "Ability::miracle()" in proposal.expression
    assert ".casting(&[CastingOption::Miracle(ManaCost::NONE)])" in proposal.expression


def test_a_modal_spells_heading_and_bullets_are_one_ability() -> None:
    fixture = Path(__file__).parent / "fixtures" / "phase-draft-card.json"
    abrade = cast(card_store.Json, json.loads(fixture.read_text())["abrade"])
    proposal = draft.compose(
        record("Abrade", str(abrade["oracle_text"])), abrade, tuple
    )
    assert proposal.complete
    assert proposal.expression.startswith(
        "Printed::Abrade.abilities(&[\n    Ability::modal(&Modal::choose_one(&["
    )
    assert proposal.expression.endswith("])),\n]).card()")


def test_an_additional_cost_line_is_the_faces_additional_cost() -> None:
    build = draft.Build(
        additional=["CostPart::discard(Filter::Any)"],
        face_lines=["As an additional cost to cast this spell, discard a card."],
    )
    assert draft.definition(
        record("Example", "Draw two cards."),
        [draft.Ability(draft.SPELL, ("draw(you(), 2)",))],
        [],
        build,
    ) == (
        "Printed::Example.additional_cost(&[CostPart::discard(Filter::Any)])"
        ".abilities(&[\n    Ability::spell().effect(&draw(you(), 2)),\n]).card()"
    )


def visionary() -> card_store.Json:
    fixture = Path(__file__).parent / "fixtures" / "phase-draft.json"
    return cast(card_store.Json, json.loads(fixture.read_text())["visionary"])


def test_a_phase_ability_an_audited_card_also_says_is_audited() -> None:
    text = "When this creature enters, draw a card."
    audited = draft.Candidate(text, phase_draft.Ability("Ability::etb_draw()"), "Seer")
    proposal = draft.compose(
        record("Visionary", text, type_line="Creature — Elf"),
        visionary(),
        lambda: (audited,),
    )
    assert proposal.complete
    # The expression is still Phase's.
    assert "Ability::etb_draw()" not in proposal.expression
    assert proposal.audits == (draft.Audit(0, "Seer", "when ~ enters, draw a card."),)


def test_a_spell_one_audited_card_says_whole_is_audited() -> None:
    whole = draft.Candidate(
        "Scry 1.\nDraw a card.",
        phase_draft.Ability(draft.SPELL, ("sequence(&[scry(you(), 1)])",)),
        "Seer's Lore",
    )
    proposal = draft.compose(
        record("Opt", "Scry 1.\nDraw a card."), opt(), lambda: (whole,)
    )
    assert proposal.complete
    assert "scry(you(), 1), draw(you(), 1)" in proposal.expression
    assert proposal.audits == (draft.Audit(0, "Seer's Lore", "scry 1. draw a card."),)


def test_a_spell_an_audited_card_says_in_part_is_not_audited() -> None:
    cantrip = draft.Candidate(
        "Draw a card.", phase_draft.Ability(draft.SPELL, ("draw(you(), 1)",)), "Wisps"
    )
    proposal = draft.compose(
        record("Opt", "Scry 1.\nDraw a card."), opt(), lambda: (cantrip,)
    )
    assert proposal.complete
    assert proposal.audits == ()


def test_drafter_candidates_leave_out_marked_drafts(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    head = f"// header\n{card_header.END}\n"
    body = "use crate::prelude::*;\n"
    audited, unread = tmp_path / "audited.rs", tmp_path / "unread.rs"
    audited.write_text(head + body)
    unread.write_text(marker.stamp(head + body))
    monkeypatch.setattr(
        card_files,
        "implemented",
        lambda cards, store: {"Audited": audited, "Unread": unread},
    )
    assert draft.Drafter(card.Sources()).files == {"Audited": audited}


def test_an_ability_that_calls_its_amount_x_is_marked() -> None:
    fixture = Path(__file__).parent / "fixtures" / "phase-draft.json"
    phase = cast(card_store.Json, json.loads(fixture.read_text())["harpoon sniper"])
    sniper = record(
        "Harpoon Sniper",
        str(phase["oracle_text"]),
        type_line="Creature — Merfolk Archer",
    )
    proposal = draft.compose(sniper, phase, tuple)
    assert proposal.complete
    assert ".where_x().target(" in proposal.expression
    cantrip = draft.compose(record("Opt", "Scry 1.\nDraw a card."), opt(), tuple)
    assert "where_x" not in cantrip.expression


def test_a_recipient_named_before_equal_to_is_marked() -> None:
    context = render_diff.Context(("Strike",), spell=True)
    ability = phase_draft.Ability("Ability::spell()")
    strike = (
        "~ deals damage to target creature equal to the number of lands you control."
    )
    other = (
        "~ deals damage equal to the number of lands you control to target creature."
    )
    assert draft.worded(ability, [strike], context).builder.endswith(
        ".recipient_first()"
    )
    assert draft.worded(ability, [other], context).builder == ability.builder


def test_a_channel_ability_says_its_ability_word_once() -> None:
    channel = 'Ability::channel(mana("{R}"))'
    assert draft.definition(
        record("Example", "", type_line="Creature"),
        [
            draft.Ability(channel, flavor_word="Channel"),
            draft.Ability("Ability::offspring()", flavor_word="Threshold"),
        ],
        [],
        draft.Build(),
    ).endswith('.flavor_words(&[FlavorWord::new(1, "Threshold")]).card()')
