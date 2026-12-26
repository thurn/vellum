from vellum_tools import render_diff
from vellum_tools.draft_wording import (
    body,
    join_marks,
    reference_marks,
    same_but_for_wordings,
    wordings,
)
from vellum_tools.phase_draft.build import Ability


def joins(*names: str) -> str:
    listed = ", ".join(f"Join::{name}" for name in names)
    return f".joined(&[{listed}])"


def test_then_and_and_are_read_from_the_line() -> None:
    gift = (
        "Put a +1/+1 counter on target creature, then put a +1/+1 counter on each "
        "creature you control with a +1/+1 counter on it."
    )
    assert join_marks([gift]) == joins("Then")
    drain = "Target player mills two cards, draws two cards, and loses 2 life."
    assert join_marks([drain]) == joins("And", "And")


def test_you_is_marked_only_when_no_instruction_leaves_it_out() -> None:
    cutpurse = (
        "Whenever Dimir Cutpurse deals combat damage to a player, that player "
        "discards a card and you draw a card."
    )
    assert join_marks([cutpurse]) == ".says_you()" + joins("And")
    assert join_marks(
        ["Draw a card. You draw a card."]
    ) == ".says_you_at(&[1])" + joins("Stop")


def test_a_timing_restriction_is_no_instruction() -> None:
    assert join_marks(["{T}: Draw a card. Activate only as a sorcery."]) == ""


def test_every_join_of_the_line_is_recorded() -> None:
    line = "Draw a card, then discard a card. Then scry 1 and you gain 1 life."
    assert join_marks([line]) == joins("Then", "StopThen", "And")


def test_a_file_without_the_marks_is_the_same_draft() -> None:
    marked = (
        "Printed::Opt\n    .abilities(&[A])\n    .wordings(&[\n        "
        "Wording::of(0)\n            .joined(&[Join::Then])\n            "
        ".refers(&[(1, Reference::That(ReferenceNoun::Card))]),\n    ])\n    .card()"
    )
    assert same_but_for_wordings("Printed::Opt.abilities(&[A]).card()", marked)
    assert not same_but_for_wordings("Printed::Opt.abilities(&[B]).card()", marked)


def references(line: str, name: str = "Test Card") -> str:
    return reference_marks([line], render_diff.context_of(name, [name], False))


def test_words_for_an_object_are_numbered_as_the_text_says_them() -> None:
    ghoul = (
        "Whenever a creature dealt damage by Abattoir Ghoul this turn dies, you gain "
        "life equal to that creature's toughness. (It died.)"
    )
    assert "(1, Reference::That(ReferenceNoun::Creature))" in references(
        ghoul, "Abattoir Ghoul"
    )
    mage = "Whenever this creature deals damage to a player, you may have it fight."
    assert "(1, Reference::It)" in references(mage)
    # "Equipped creature" is counted, and no mark says it.
    ring = "Equipped creature gets +1/+1 as long as it's blue."
    assert references(ring) == ".refers(&[(1, Reference::It)])"


def test_a_player_or_a_new_object_is_no_word_for_an_object() -> None:
    assert references("Target creature's controller discards that player's card.") == ""


def test_a_face_lists_the_wordings_of_its_marked_abilities() -> None:
    marked = Ability("Ability::spell()", wording=".says_you()")
    assert wordings([Ability("A"), marked]) == (
        ".wordings(&[Wording::of(1).says_you()])"
    )
    assert wordings([Ability("A")]) == ""


def test_a_keyword_grant_is_no_instruction_of_its_own() -> None:
    line = "Target creature gets +1/+3 and gains flying until end of turn. Untap it."
    assert join_marks([line]) == ""


def test_a_full_stop_is_recorded_where_the_renderer_would_run_on() -> None:
    drain = "Each opponent loses 1 life. You gain life equal to the life lost this way."
    assert join_marks([drain]) == joins("Stop")


def test_you_is_listed_where_only_some_instructions_name_you() -> None:
    lines = (
        "Draw a card, then you lose life equal to the number of cards in your hand.",
    )
    assert join_marks(lines) == ".says_you_at(&[1]).joined(&[Join::Then])"


def test_a_verb_that_two_counters_share_is_recorded() -> None:
    lines = (
        "Put a +1/+1 counter on target creature and a +1/+1 counter on up to one "
        "target Merfolk.",
    )
    assert join_marks(lines) == ".joined(&[Join::AndShared])"


def test_a_colon_inside_a_quoted_ability_ends_no_cost() -> None:
    line = 'You draw a card. Create a token with "Sacrifice this token: Add {C}."'
    assert body(line) == line
    assert body("{2}: You draw a card.") == "You draw a card."


def test_a_granted_ability_that_names_you_is_worded() -> None:
    dagger = (
        'Enchanted creature has "{T}: This creature deals 1 damage to target player or '
        'planeswalker. You draw a card."'
    )
    assert wordings([], 1, dagger) == ".wordings(&[Wording::of_grant(0).says_you()])"
    assert wordings([], 2, dagger) == ""


def test_a_subject_said_by_name_is_still_an_instruction() -> None:
    line = (
        "Whenever a creature dealt damage by Axelrod Gunnarson this turn dies, you gain "
        "1 life and Axelrod Gunnarson deals 1 damage to target player or planeswalker."
    )
    context = render_diff.context_of(
        "Axelrod Gunnarson", ["Axelrod Gunnarson"], legendary=True
    )
    assert join_marks([line], context) == joins("And")
    pronoun = (
        "Whenever you cast a noncreature spell, put a +1/+1 counter on Machine Man and "
        "he gains flying until end of turn."
    )
    assert join_marks([pronoun]) == joins("And")


def test_putting_back_what_was_looked_at_is_no_join_of_its_own() -> None:
    line = (
        "Look at the top three cards of your library, then put them back in any order. "
        "You may shuffle."
    )
    assert join_marks([line]) == joins("Stop")
