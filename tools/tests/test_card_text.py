"""The card-text check: each kind of mismatch it reports, and what passes."""

import argparse
import json
from pathlib import Path

import pytest

from vellum_tools import card_text, card_words, render_diff
from vellum_tools.card_store import Json
from vellum_tools.card_ingest import marker
from vellum_tools.render_diff import Diff, Face

MATCH = Diff(lines=[], causes=[])
WORDING = Diff(
    lines=["Card: draw [-a-] {+one+} card ."],
    causes=[],
    pairs=[("draw a card .", "draw one card .")],
)


def entry(reason: str = "wording", diff: Diff = WORDING) -> dict[str, object]:
    return {"reason": reason, "note": "the same instruction", "diff": diff.lines}


def test_a_match_or_a_pinned_difference_passes() -> None:
    diffs = {"Card": WORDING, "Other": MATCH}
    assert card_text.problems(diffs, {"Card": entry()}, ()) == []


def test_a_difference_nothing_pins_fails_and_prints_it() -> None:
    (problem,) = card_text.problems({"Card": WORDING}, {}, ())
    assert "Card differs from its Oracle text" in problem
    assert "draw [-a-] {+one+} card" in problem


def test_a_changed_difference_fails() -> None:
    changed = Diff(lines=["Card: something else"], causes=[])
    (problem,) = card_text.problems({"Card": changed}, {"Card": entry()}, ())
    assert "other than its entry pins" in problem


def test_an_entry_for_a_matching_card_passes_and_for_a_missing_card_fails() -> None:
    pinned: Json = {"Card": entry(), "Gone": entry()}
    found = card_text.problems({"Card": MATCH}, pinned, ())
    assert found == ["Gone has an entry but no card file: drop its entry"]
    said = card_text.unneeded({"Card": MATCH}, pinned, ())
    assert said == {
        "Card": "Card now matches its Oracle text: its entry in card-text-allowlist.json can go"
    }


def test_an_unneeded_entry_does_not_hide_a_later_mismatch() -> None:
    old = Diff(lines=["Card: something older"], causes=[])
    pinned: Json = {"Card": entry(diff=old)}
    assert card_text.problems({"Card": MATCH}, pinned, ()) == []
    assert card_text.unneeded({"Card": WORDING}, pinned, ()) == {}
    (problem,) = card_text.problems({"Card": WORDING}, pinned, ())
    assert "other than its entry pins" in problem


def test_a_malformed_unneeded_entry_still_fails() -> None:
    bad: Json = {"Card": {"reason": "close enough", "note": "n", "diff": []}}
    assert card_text.problems({"Card": MATCH}, bad, ()) == [
        "Card: reason must be one of wording, partial"
    ]


def test_accepting_a_card_says_that_its_entry_can_go(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    allowlist = tmp_path / "allowlist.json"
    allowlist.write_text(json.dumps({"Card": entry()}), encoding="utf-8")
    monkeypatch.setattr(card_text, "ALLOWLIST", allowlist)
    why = card_text.accepted("Card", MATCH, False)
    assert why is not None and why.endswith("its entry in allowlist.json can go")
    assert card_text.accepted("Other", MATCH, False) is None


def test_prune_text_removes_exactly_the_unneeded_entries(
    tmp_path: Path, monkeypatch: pytest.MonkeyPatch
) -> None:
    same = compared("Reveal that card.", "Reveal it.")
    stale_pins = {"reason": "wording", "note": "n", "missing": ["x"], "extra": []}
    keeps = {
        "Pinned": entry(),
        "Changed": entry(diff=Diff(lines=["something else"], causes=[])),
        "Whole": entry(diff=same),
        "Exact": stale_pins,
        "Gone": entry(),
    }
    goes = {"Matching": entry(), "Same words": stale_pins}
    allowlist = tmp_path / "allowlist.json"
    allowlist.write_text(json.dumps({**keeps, **goes}), encoding="utf-8")
    monkeypatch.setattr(card_text, "ALLOWLIST", allowlist)
    diffs = {
        "Pinned": WORDING,
        "Changed": WORDING,
        "Whole": same,
        "Exact": same,
        "Matching": MATCH,
        "Same words": same,
    }
    monkeypatch.setattr(render_diff, "rendered", lambda _names: [])
    monkeypatch.setattr(card_text, "compare_all", lambda _texts: (diffs, {"Exact"}))
    assert card_text.run_prune(argparse.Namespace()) == 0
    assert json.loads(allowlist.read_text(encoding="utf-8")) == keeps


def test_a_partial_entry_passes() -> None:
    pinned: Json = {"Card": entry("partial")}
    assert card_text.problems({"Card": WORDING}, pinned, ()) == []


def test_an_entry_needs_a_known_reason_and_a_note() -> None:
    bad: Json = {"Card": {"reason": "close enough", "note": " ", "diff": WORDING.lines}}
    assert card_text.problems({"Card": WORDING}, bad, ()) == [
        "Card: reason must be one of wording, partial",
        "Card: say in `note` why the texts differ",
    ]


def compared(oracle: str, rendered: str) -> Diff:
    diff = render_diff.compare("Bear", [Face("Bear", oracle)], [Face("Bear", rendered)])
    assert not diff.matches
    return diff


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "When Bear enters, you and target opponent each draw a card.",
            "When Bear enters, draw a card. Target opponent draws a card.",
        ),
        (
            "Tap target creature. That creature doesn't untap.",
            "Tap target creature. It doesn't untap.",
        ),
        (
            "Threshold — Whenever this creature attacks, draw a card, then mill two cards.",
            "Whenever this creature attacks, draw a card. Mill two cards.",
        ),
        (
            "Mill X cards, where X is the number of Forests you control.",
            "Mill a number of cards equal to the number of Forests you control.",
        ),
        (
            "Exile target permanent that's one or more colors.",
            "Exile target colored permanent.",
        ),
        (
            "This creature becomes a Human Warrior with base power and toughness 3/3.",
            "This creature becomes a 3/3 Human Warrior.",
        ),
        (
            "Draw a card for each Aura you control that's attached to a creature.",
            "Draw a card for each Aura you control attached to a creature.",
        ),
        (
            "This spell costs {1} less to cast during your turn.",
            "This spell costs {1} less to cast if it's your turn.",
        ),
        (
            "Return target land card from your graveyard to the battlefield tapped.",
            "Return target land card in your graveyard to the battlefield tapped "
            "under its owner's control.",
        ),
        ("They lose 3 life.", "That player loses 3 life."),
        (
            "Discard all the cards in your hand, then draw that many cards plus one.",
            "Discard your hand, then draw that many cards plus one.",
        ),
        (
            "You gain life equal to the number of cards in your hand.",
            "You gain 1 life for each card in your hand.",
        ),
        (
            "Citizens you control get an additional +1/+1 until end of turn.",
            "Citizens you control get +1/+1 until end of turn.",
        ),
        (
            "Return it with two additional +1/+1 counters on it.",
            "Return it with two +1/+1 counters on it.",
        ),
        (
            "If one or more tokens would be created under your control, twice that many of "
            "those tokens are created instead.",
            "If an effect would create one or more tokens under your control, it creates "
            "twice that many of those tokens instead.",
        ),
        (
            "When this enters, if it was cast, draw a card.",
            "When this enters, if you cast it, draw a card.",
        ),
        (
            "When this enters, for each {U}{U} spent to cast it, draw a card.",
            "When this enters, draw a card for each {U}{U} spent to cast it.",
        ),
        (
            "{2}: Enchanted land becomes a legendary 8/12 Spirit creature with trample "
            "until end of turn. It's still a land.",
            "{2}: Enchanted land becomes a legendary 8/12 Spirit creature with trample "
            "in addition to its other types until end of turn.",
        ),
        (
            "When enchanted Forest is put into a graveyard, you may return Bear from your "
            "graveyard to your hand.",
            "When enchanted Forest dies, if Bear is a card you own, you may return Bear "
            "to its owner's hand.",
        ),
        (
            "Return target card with mana value less than or equal to its power.",
            "Return target card with mana value X or less, where X is its power.",
        ),
    ],
)
def test_the_same_words_pass_except_for_a_card_that_needs_its_exact_text(
    oracle: str, rendered: str
) -> None:
    diff = compared(oracle, rendered)
    assert card_text.problems({"Bear": diff}, {}, ()) == []
    (problem,) = card_text.problems({"Bear": diff}, {}, {"Bear"})
    assert "needs its exact text" in problem
    exact: Json = {"Bear": entry(diff=diff)}
    assert card_text.problems({"Bear": diff}, exact, {"Bear"}) == []
    # The card keeps that entry when an oracle confirms it later.
    assert card_text.problems({"Bear": diff}, exact, ()) == []


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        ("Draw a card. You gain 2 life.", "Draw a card."),
        (
            "You gain life equal to the number of cards in your hand.",
            "You gain 2 life for each card in your hand.",
        ),
        ("You may draw a card.", "Draw a card."),
        (
            "You may pay {1}. If you do, draw a card.",
            "You may pay {1}. Draw a card.",
        ),
        ("Flashback {5}{B}{B}", "Flashback {5}{B}"),
        ("Draw two cards.", "Draw a card."),
        (
            "Mill X cards, where X is the number of Forests you control.",
            "Mill a number of cards equal to the number of Swamps you control.",
        ),
        ("Draw a card, then discard a card.", "Discard a card, then draw a card."),
        (
            "Draw two cards, then discard three cards.",
            "Draw three cards, then discard two cards.",
        ),
        ("Target creature can't block.", "Target creature blocks."),
        ("Exile it until end of turn.", "Exile it."),
        ("Destroy target creature you control.", "Destroy target creature."),
        ("Return it under its owner's control.", "Return it under your control."),
    ],
)
def test_a_difference_in_what_a_card_does_fails_until_an_entry_pins_its_words(
    oracle: str, rendered: str
) -> None:
    diff = compared(oracle, rendered)
    (problem,) = card_text.problems({"Bear": diff}, {}, ())
    assert "Bear differs from its Oracle text" in problem
    # The entry that the failure prints is one the check accepts.
    printed = json.loads("{" + problem.split("  entry: ")[1] + "}")
    assert card_text.problems({"Bear": diff}, printed, ()) == []
    assert card_text.problems({"Bear": diff}, printed, {"Bear"})


def test_an_entry_for_a_card_that_now_has_the_same_words_passes() -> None:
    diff = compared("Reveal that card.", "Reveal it.")
    pinned: Json = {
        "Bear": {"reason": "wording", "note": "n", "missing": ["x"], "extra": []}
    }
    assert card_text.problems({"Bear": diff}, pinned, ()) == []
    said = card_text.unneeded({"Bear": diff}, pinned, ())["Bear"]
    assert said.startswith("Bear now has the words of its Oracle text")
    # A card that needs its exact text still needs an entry that pins it.
    assert card_text.unneeded({"Bear": diff}, pinned, {"Bear"}) == {}
    (problem,) = card_text.problems({"Bear": diff}, pinned, {"Bear"})
    assert "other than its entry pins" in problem


def test_an_entry_may_not_rely_on_a_game_of_two_players() -> None:
    diff = compared("Its controller loses 1 life.", "That player loses 1 life.")
    entry = {"reason": "wording", "diff": diff.lines}
    for note in (
        "The game has two players, so these are the same.",
        "The same in a two-player game.",
        "There is only one opponent.",
    ):
        pinned: Json = {"Bear": {**entry, "note": note}}
        (problem,) = card_text.problems({"Bear": diff}, pinned, ())
        assert "games have up to six" in problem


def test_every_opponent_is_not_the_one_opponent_that_oracle_names() -> None:
    """The texts of Villainous Wrath and Bloodghast as they were when both misplayed."""
    for oracle, rendered in (
        (
            "Target opponent loses life equal to the number of creatures they control.",
            "Target opponent loses life equal to the number of creatures your opponents control.",
        ),
        (
            "This has haste as long as an opponent has 10 or less life.",
            "This has haste as long as each opponent's life total is at most 10.",
        ),
    ):
        diff = compared(oracle, rendered)
        (unpinned,) = card_text.problems({"Bear": diff}, {}, ())
        assert "Bear differs from its Oracle text" in unpinned
        pinned: Json = {"Bear": entry(diff=diff)}
        (refused,) = card_text.problems({"Bear": diff}, pinned, ())
        assert "names every opponent where Oracle does not" in refused


def test_each_opponent_and_your_opponents_are_the_same_words() -> None:
    diff = compared(
        "Creatures your opponents control get -1/-1.",
        "Creatures each opponent controls get -1/-1.",
    )
    assert card_text.problems({"Bear": diff}, {}, ()) == []


def test_cards_your_opponents_drew_are_those_each_opponent_drew() -> None:
    assert card_words.spoken(
        "1 less to cast for each card your opponents have drawn this turn."
    ) == card_words.spoken("1 less to cast for each card each opponent drew this turn.")


def test_a_creatures_power_and_toughness_said_apart_are_its_size() -> None:
    assert card_words.spoken(
        "Whenever a 1/1 creature you control enters, draw a card."
    ) == card_words.spoken(
        "Whenever a creature you control with power 1 with toughness 1 enters, draw a card."
    )


def test_a_void_spells_instead_is_its_rendered_otherwise() -> None:
    oracle = (
        "Target creature gets -2/-2 until end of turn.\nVoid — That creature gets "
        "-10/-10 until end of turn instead if a nonland permanent left the "
        "battlefield this turn or a spell was warped this turn."
    )
    rendered = (
        "If a nonland permanent left the battlefield this turn or a spell was warped "
        "this turn, target creature gets -10/-10 until end of turn. Otherwise, it "
        "gets -2/-2 until end of turn."
    )
    diff = render_diff.compare(
        "Bear",
        [Face("Bear", oracle, spell=True)],
        [Face("Bear", rendered, spell=True)],
    )
    assert card_text.problems({"Bear": diff}, {}, ()) == []
    other = compared(
        "Draw a card.", "If you control a Swamp, scry 1. Otherwise, draw a card."
    )
    assert card_text.problems({"Bear": other}, {}, ())


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "When this Class enters, draw a card.",
            "When Bear enters, draw a card.",
        ),
        (
            "If this creature didn't enter the battlefield this turn, return it.",
            "If this creature didn't enter this turn, return it.",
        ),
        (
            "II — Until end of turn, whenever a Kraken or Octopus attacks, draw a card.",
            "II — Whenever a Kraken or Octopus attacks this turn, draw a card.",
        ),
        (
            "Target artifact becomes an artifact creature until end of turn.",
            "Target artifact becomes an artifact creature in addition to its other "
            "types until end of turn.",
        ),
        (
            "Enchanted creature doesn't untap during its controller's untap step.",
            "Enchanted creature doesn't untap during your untap step.",
        ),
        (
            "{T}: Choose a color. Add an amount of mana of that color equal to the number "
            "of creatures you control.",
            "{T}: Add X mana of any one color, where X is the number of creatures you "
            "control.",
        ),
        (
            "Mill four cards. You may put a land card from among the cards milled this way "
            "into your hand.",
            "Mill four cards. You may put a land card from among them into your hand.",
        ),
        (
            "Mill four cards. Then put a Faerie card from among the milled cards into your "
            "hand.",
            "Mill four cards. Then put a Faerie card from among them into your hand.",
        ),
        (
            "This enchantment becomes a 3/3 Monk creature with haste in addition to its "
            "other types until end of turn.",
            "This enchantment becomes a 3/3 Monk creature with haste until end of turn.",
        ),
        (
            "If a creature you control would deal damage, it deals twice that much "
            "damage instead.",
            "If a creature you control would deal damage to a permanent or player, it "
            "deals double that damage to that permanent or player instead.",
        ),
        (
            "Whenever a source you control deals noncombat damage to an opponent, if "
            "you control four or more lands, this creature deals that amount of damage "
            "to any target.",
            "Whenever a source you control deals noncombat damage to an opponent, if "
            "you control four or more lands, this creature deals that much damage "
            "to any target.",
        ),
        (
            "Look at the top card of your library. If it's a land card, you may put it "
            "onto the battlefield. If you don't put the card onto the battlefield, put "
            "it into your hand.",
            "Look at the top card of your library. If it's a land card, you may put it "
            "onto the battlefield. Otherwise, put it into your hand.",
        ),
        (
            "Draw a card.\nDelirium — If there are four or more card types among cards "
            "in your graveyard, you gain 2 life.",
            "Delirium — Draw a card. If there are four or more card types among cards "
            "in your graveyard, you gain 2 life.",
        ),
        (
            "If a creature you controlled died this turn, draw a card.",
            "If a creature died under your control this turn, draw a card.",
        ),
        (
            "II — Until end of turn, whenever a creature you control enters, draw a card.",
            "II — Whenever a creature you control enters this turn, draw a card.",
        ),
        (
            "II — Until end of turn, whenever you cast a noncreature spell, draw a card.",
            "II — Whenever you cast a noncreature spell this turn, draw a card.",
        ),
        (
            "Destroy all enchantments of the color of your choice.",
            "Choose a color. Destroy all enchantments of the chosen color.",
        ),
        (
            "Destroy all creatures of the creature type of your choice.",
            "Choose a creature type. Destroy all creatures of the chosen type.",
        ),
    ],
)
def test_two_wordings_of_one_instruction_have_the_same_words(
    oracle: str, rendered: str
) -> None:
    diff = compared(oracle, rendered)
    assert card_text.problems({"Bear": diff}, {}, ()) == []


def test_and_or_and_attacking_with_creatures_are_phrasing() -> None:
    for oracle, rendered in (
        (
            "Draw a card for each instant and/or sorcery card in your graveyard.",
            "Draw a card for each instant or sorcery card in your graveyard.",
        ),
        (
            "Whenever one or more creatures you control attack, draw a card.",
            "Whenever you attack with one or more creatures, draw a card.",
        ),
    ):
        assert card_text.problems({"Bear": compared(oracle, rendered)}, {}, ()) == []
    two = compared(
        "Whenever you attack with two or more creatures, draw a card.",
        "Whenever you attack with one or more creatures, draw a card.",
    )
    assert card_text.problems({"Bear": two}, {}, ())


def test_another_spell_this_turn_is_a_spell_for_a_spells_own_cost() -> None:
    cost = "This spell costs {2} less to cast if you've cast %s spell this turn."
    diff = render_diff.compare(
        "Bear",
        [Face("Bear", cost % "another", spell=True)],
        [Face("Bear", cost % "a", spell=True)],
    )
    assert card_text.problems({"Bear": diff}, {}, ()) == []
    drawn = "Draw a card if you've cast %s spell this turn."
    assert card_text.problems(
        {"Bear": compared(drawn % "another", drawn % "a")}, {}, ()
    )


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "Whenever ~ attacks, they lose half their life, rounded up.",
            "Whenever ~ attacks, that player loses half their life, rounded up.",
        ),
        (
            "For each other player, exile up to one target creature that player controls.",
            "For each opponent, exile up to one target creature that player controls.",
        ),
        (
            "Exile it. You may play that card from exile this turn.",
            "Exile it. You may play that card this turn.",
        ),
        (
            "Whenever a creature dies, return that card under your control.",
            "Whenever a creature dies, return that creature to the battlefield under your"
            " control.",
        ),
        (
            "Until end of turn, whenever you cast a spell, copy it.",
            "Whenever you cast a spell this turn, copy that spell.",
        ),
        (
            "Put a land card from among the milled cards into your hand.",
            "Put a land card from among them into your hand.",
        ),
        (
            "Sacrifice any number of permanents you control, then draw that many cards.",
            "You may sacrifice any number of permanents. Draw that many cards.",
        ),
        (
            "Choose a color. Add one mana of that color for each different power among"
            " creatures you control.",
            "Add X mana of any one color, where X is the number of different powers"
            " among creatures you control.",
        ),
        (
            "You may cast the exiled card without paying its mana cost.",
            "You may cast that card without paying its mana cost.",
        ),
        (
            "~ has flash as long as you control a Desert.",
            "If you control a Desert, you may cast ~ as though it had flash.",
        ),
        (
            "~ can't be blocked if you've committed a crime this turn.",
            "~ can't be blocked as long as you've committed a crime this turn.",
        ),
        (
            "~ can't attack if it attacked during your last turn.",
            "~ can't attack as long as it attacked during your last turn.",
        ),
        (
            "At the beginning of combat on your turn, if you control one or more Eggs,"
            " sacrifice an Egg.",
            "At the beginning of combat on your turn, if you control an Egg,"
            " sacrifice an Egg.",
        ),
        (
            "Destroy it if its power is exactly 20.",
            "Destroy it if its power is 20.",
        ),
        (
            "Whenever a face-down permanent you control is turned face up, draw a card.",
            "Whenever a permanent you control is turned face up, draw a card.",
        ),
        (
            "If excess damage was dealt to that creature this way, investigate.",
            "If that creature is dealt excess damage this way, investigate.",
        ),
        (
            "Each opponent loses 3 life unless they sacrifice a creature.",
            "Each opponent loses 3 life unless they sacrifice a creature of their choice.",
        ),
        (
            "When ~ enters, until end of turn, whenever a creature you control attacks,"
            " draw a card.",
            "When ~ enters, whenever a creature you control attacks this turn, draw a"
            " card.",
        ),
        (
            "Whenever ~ attacks while you don't control another Dinosaur, draw a card.",
            "Whenever ~ attacks while you control no other Dinosaurs, draw a card.",
        ),
        (
            "~'s power is equal to the number of creatures you control that are Fungi"
            " and/or Saprolings.",
            "~'s power is equal to the number of Fungus or Saproling creatures you"
            " control.",
        ),
        (
            "Search your library for a card, then shuffle. You create a Treasure token.",
            "Search your library for a card, then shuffle. Create a Treasure token.",
        ),
        ("You draw a card and you lose 1 life.", "You draw a card and lose 1 life."),
        (
            "exile target card from a graveyard . if a creature card is exiled this way , "
            "you gain 2 life . if a noncreature card is exiled this way , draw a card .",
            "exile target card from a graveyard . if a creature card was exiled this way , "
            "you gain 2 life . otherwise , if a noncreature card was exiled this way , draw a card .",
        ),
        (
            "If a noncreature card is exiled this way, draw a card.",
            "If a noncreature card was exiled this way, draw a card.",
        ),
        (
            "If you exiled a land card this way, draw a card.",
            "If at least one land card was exiled this way, draw a card.",
        ),
        (
            "exile the top two cards of target opponent's library face down .",
            "target opponent exiles the top two cards of their library face down .",
        ),
        (
            "~ enters tapped if it's not your turn .",
            "~ enters tapped unless it's your turn .",
        ),
        (
            "choose another player . that player gains control of target treasure you "
            "control . you draw a card .",
            "an opponent gains control of target treasure you control . draw a card .",
        ),
        (
            "you may cast the exiled card this turn . at the beginning of the next combat "
            "phase this turn , draw a card .",
            "you may cast that card until end of turn . at the beginning of the next "
            "combat this turn , draw a card .",
        ),
        (
            "destroy target permanent . its controller may search their library for a land card .",
            "destroy target permanent . that player may search their library for a land card .",
        ),
        (
            "if the discarded card was an artifact card , exile it from your graveyard .",
            "if it's an artifact card , exile it .",
        ),
        (
            "draw a card if an opponent controls four or more nonbasic lands .",
            "draw a card if the greatest the number of nonbasic lands you control "
            "among each opponent is at least 4 .",
        ),
        (
            "draw a card if an opponent has eight or more cards in their graveyard .",
            "draw a card if the greatest the number of cards in your graveyard "
            "among each opponent is at least 8 .",
        ),
        (
            "destroy target artifact . if its mana value was 2 or less , draw a card .",
            "destroy target artifact . if its mana value is at most 2 , draw a card .",
        ),
        (
            "draw a card if you've discarded a card this turn.",
            "draw a card if you discarded a card this turn.",
        ),
        (
            "~ costs {x} less to cast , where x is the greatest number of artifacts an "
            "opponent controls .",
            "~ costs {x} less to cast , where x is the greatest the number of artifacts "
            "you control among each opponent .",
        ),
        (
            "draw a card if an opponent controls no basic lands .",
            "draw a card if the least the number of basic lands you control among each "
            "opponent is equal to 0 .",
        ),
        (
            "you may pay {0} rather than pay ~'s mana cost .",
            "you may cast ~ without paying its mana cost .",
        ),
        (
            "if you have more life than an opponent , ~ gains flying .",
            "if your life total is greater than the least your life total among each "
            "opponent , ~ gains flying .",
        ),
    ],
)
def test_phrases_that_oracle_text_uses_for_one_another(
    oracle: str, rendered: str
) -> None:
    assert card_text.problems({"Bear": compared(oracle, rendered)}, {}, ()) == []


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "destroy each artifact with mana value x or less .",
            "destroy all artifacts with mana value x or less .",
        ),
        (
            "you may play them until the end of your next turn .",
            "until the end of your next turn , you may play those cards .",
        ),
    ],
)
def test_two_oracle_phrasings_of_one_instruction_use_the_same_words(
    oracle: str, rendered: str
) -> None:
    diff = Diff(lines=[], causes=[], pairs=[(oracle, rendered)])
    found = card_words.difference(diff)
    assert (found.missing, found.extra, found.order) == ([], [], "")


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "at the beginning of each player's end step , draw a card .",
            "at the beginning of each end step , draw a card .",
        ),
        (
            "target creature gets -5/-5 . descend 4 — that creature gets -10/-10 instead if x .",
            "target creature gets -5/-5 . it gets -10/-10 instead if x .",
        ),
    ],
)
def test_each_players_step_and_a_later_descend_are_phrasing(
    oracle: str, rendered: str
) -> None:
    assert card_words.spoken(oracle) == card_words.spoken(rendered)


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "if ~ has one or more +1/+1 counters on it, draw a card.",
            "if ~ has a +1/+1 counter on it, draw a card.",
        ),
        (
            "tap one or two target creatures an opponent controls.",
            "tap one or two target creatures your opponents control.",
        ),
        (
            "if a permanent entering the battlefield causes an ability to trigger.",
            "if a permanent entering causes an ability to trigger.",
        ),
    ],
)
def test_one_counter_and_an_opponents_targets_are_phrasing(
    oracle: str, rendered: str
) -> None:
    assert card_words.spoken(oracle) == card_words.spoken(rendered)


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "the number of tapped creatures that opponent controls.",
            "the number of tapped creatures that player controls.",
        ),
        (
            "target creature becomes a copy of target creature card in exile.",
            "target creature becomes a copy of target exiled creature card.",
        ),
    ],
)
def test_that_opponent_and_a_card_in_exile_are_phrasing(
    oracle: str, rendered: str
) -> None:
    assert card_words.spoken(oracle) == card_words.spoken(rendered)


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "its owner shuffles it into their library.",
            "shuffle it into its owner's library.",
        ),
        (
            "if a creature card is revealed this way, draw a card.",
            "if it's a creature card, draw a card.",
        ),
        (
            "draw a card for each verse counter on ~.",
            "draw a number of cards equal to the number of verse counters on ~.",
        ),
    ],
)
def test_shuffles_reveals_and_counter_draws_are_phrasing(
    oracle: str, rendered: str
) -> None:
    assert card_words.spoken(oracle) == card_words.spoken(rendered)


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "you may put a land card from among the cards milled this way into your hand.",
            "you may put a land card from among them into your hand.",
        ),
        (
            "artifact creatures you control get +1/+0 until end of turn.",
            "creature artifacts you control get +1/+0 until end of turn.",
        ),
        (
            "when ~ enters, you gain life equal to its power.",
            "when ~ enters, you gain life equal to ~'s power.",
        ),
    ],
)
def test_milled_cards_type_order_and_its_power_are_phrasing(
    oracle: str, rendered: str
) -> None:
    diff = Diff(lines=[], causes=[], pairs=[(oracle, rendered)])
    assert card_words.difference(diff).same


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "Other Elves you control get +1/+1.",
            "Other Elf creatures you control get +1/+1.",
        ),
        (
            "Other Clerics you control get +1/+1.",
            "Other Cleric creatures you control get +1/+1.",
        ),
        (
            "Other Soldiers you control get +1/+1.",
            "Other Soldier creatures you control get +1/+1.",
        ),
        (
            "~ deals X damage to any target, where X is the number of lands you control.",
            "~ deals damage equal to the number of lands you control to any target.",
        ),
        (
            "Each creature gets -1/-1 until end of turn.",
            "All creatures get -1/-1 until end of turn.",
        ),
        (
            "Draw cards equal to the number of instant cards in your graveyard.",
            "Draw a card for each instant card in your graveyard.",
        ),
    ],
)
def test_counts_and_groups_said_two_ways_have_the_same_words(
    oracle: str, rendered: str
) -> None:
    assert card_words.difference(compared(oracle, rendered)).same


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "As long as enchanted permanent is a creature, it gets +2/+1.",
            "Enchanted permanent gets +2/+1 as long as enchanted permanent is a creature.",
        ),
        (
            "Return target Ninja or Rogue creature card to your hand.",
            "Return target Ninja creature or Rogue creature card to your hand.",
        ),
        (
            "Return target creature or Vehicle card to your hand.",
            "Return target creature card or Vehicle card to your hand.",
        ),
        (
            "Whenever this creature blocks or becomes blocked, it gets +1/+1 until end "
            "of turn.",
            "Bushido 1",
        ),
        (
            "It deals damage equal to twice the number of Vehicles you control to "
            "target creature.",
            "It deals 2 damage for each Vehicle you control to target creature.",
        ),
    ],
)
def test_neon_dynasty_phrasings_have_the_same_words(oracle: str, rendered: str) -> None:
    assert card_words.difference(compared(oracle, rendered)).same


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "draw cards equal to the number of different mana values in your graveyard .",
            "draw cards equal to the number of mana values in your graveyard .",
        ),
        (
            "it connives . when it connives this way , draw a card .",
            "it connives . when you do , draw a card .",
        ),
        (
            "exile up to one other target creature . if a creature is put into exile "
            "this way , draw a card .",
            "exile up to one other target creature . if you do , draw a card .",
        ),
        (
            "exile target card . if a card is put into exile this way , draw a card .",
            "exile target card . if at least one card was exiled this way , draw a card .",
        ),
        (
            "put one of those cards into your hand .",
            "put a card from among them into your hand .",
        ),
        (
            "you may tap another untapped citizen you control .",
            "you may choose an untapped citizen you control other than ~ . tap it .",
        ),
        (
            "each player who controls a multicolored creature draws a card .",
            "if there are one or more multicolored creatures each player controls , "
            "each player draws a card .",
        ),
        (
            "~ can't be blocked as long as it is attacking alone .",
            "~ can't be blocked as long as it is attacking and there are exactly one "
            "attacking creatures .",
        ),
    ],
)
def test_a_choice_an_exile_or_a_lone_attack_said_two_ways_is_phrasing(
    oracle: str, rendered: str
) -> None:
    assert card_words.difference(compared(oracle, rendered)).same


def test_a_permanent_other_than_the_card_is_another_one() -> None:
    oracle = "When ~ enters, if you control another creature, draw a card."
    rendered = "When ~ enters, if you control a creature other than ~, draw a card."
    assert card_words.difference(compared(oracle, rendered)).same


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "when ~ enters , you gain 2 life for each time it was kicked .",
            "when ~ enters , you gain life equal to twice the number of times it was "
            "kicked .",
        ),
        (
            "it deals damage to target player or planeswalker equal to twice the number "
            "of times it was kicked .",
            "it deals damage equal to twice the number of times it was kicked to target "
            "player or planeswalker .",
        ),
        (
            "exile target nonland permanent other than ~ .",
            "exile another target nonland permanent .",
        ),
    ],
)
def test_twice_the_kicks_and_another_nonland_permanent_are_phrasing(
    oracle: str, rendered: str
) -> None:
    assert card_words.difference(compared(oracle, rendered)).same


def test_a_creature_you_control_other_than_the_card_is_another_target() -> None:
    oracle = "target creature you control other than ~ gains shroud ."
    rendered = "another target creature you control gains shroud ."
    assert card_words.difference(compared(oracle, rendered)).same


def test_a_permanent_other_than_another_object_still_differs() -> None:
    oracle = "exile target nonland permanent other than that creature ."
    rendered = "exile another target nonland permanent ."
    assert not card_words.difference(compared(oracle, rendered)).same


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "when ~ dies , if it had no time counters on it , create two tokens that "
            "are copies of it .",
            "when ~ dies , if it didn't have a time counter on it , create two tokens "
            "that are copies of it .",
        ),
        (
            "when ~ dies , if it had no +1/+1 counters on it , return it to the "
            "battlefield .",
            "when ~ dies , if it didn't have a +1/+1 counter on it , return it to the "
            "battlefield .",
        ),
        (
            "if it had no counters on it , draw a card .",
            "if it didn't have counters on it , draw a card .",
        ),
    ],
)
def test_didnt_have_a_counter_and_had_no_counters_are_phrasing(
    oracle: str, rendered: str
) -> None:
    assert card_words.difference(compared(oracle, rendered)).same


def test_up_to_one_nonland_permanent_other_than_the_card_is_up_to_one_other() -> None:
    oracle = "return up to one target nonland permanent other than ~ ."
    rendered = "return up to one other target nonland permanent ."
    assert card_words.difference(compared(oracle, rendered)).same


def test_attacking_as_the_only_creature_of_yours_is_not_attacking_alone() -> None:
    oracle = "~ can't be blocked as long as it is attacking alone ."
    rendered = (
        "~ can't be blocked as long as it is attacking and there are exactly one "
        "attacking creatures you control ."
    )
    assert not card_words.difference(compared(oracle, rendered)).same


def test_you_may_before_up_to_is_phrasing() -> None:
    oracle = (
        "you may put up to two permanent cards from among them onto the battlefield ."
    )
    rendered = "put up to two permanent cards from among them onto the battlefield ."
    assert card_words.difference(compared(oracle, rendered)).same


@pytest.mark.parametrize(
    ("counted", "chosen"),
    [
        (
            "draw a card for each gate tapped this way .",
            "draw that many cards .",
        ),
        (
            "~ gets +1/+1 until end of turn for each creature tapped this way .",
            "~ gets +x/+x until end of turn , where x is that many .",
        ),
    ],
)
def test_tapping_any_number_is_choosing_them_and_tapping_them(
    counted: str, chosen: str
) -> None:
    kind = "gates" if "gate" in counted else "creatures"
    oracle = f"you may tap any number of untapped {kind} you control . {counted}"
    said = f"choose any number of untapped {kind} you control ."
    rendered = f"{said} tap them . {chosen}"
    assert card_words.difference(compared(oracle, rendered)).same
    untapped = f"{said} {chosen}"
    assert not card_words.difference(compared(oracle, untapped)).same


def test_the_holder_of_an_ability_an_aura_gives_an_equipment_is_phrasing() -> None:
    oracle = (
        "as long as enchanted permanent is an equipment, it has "
        '"equipped creature has flying."'
    )
    rendered = (
        "as long as enchanted permanent is an equipment , it has "
        '" enchanted permanent has flying . "'
    )
    assert card_words.difference(compared(oracle, rendered)).same


def test_an_equipped_creature_is_not_an_enchanted_permanent_elsewhere() -> None:
    oracle = "equipped creature has flying ."
    rendered = "enchanted permanent has flying ."
    assert not card_words.difference(compared(oracle, rendered)).same


def test_mana_of_the_same_color_is_any_of_the_five() -> None:
    listed = ", ".join(
        f"at least three {color} mana was spent to cast it"
        for color in ("white", "blue", "black", "red")
    )
    rendered = (
        f"if {listed}, or at least three green mana was spent to cast it, draw a card."
    )
    printed = (
        "if at least three mana of the same color was spent to cast it, draw a card."
    )
    assert card_words.spoken(rendered) == card_words.spoken(printed)


def test_a_sum_over_exile_and_graveyard_is_the_total_of_both() -> None:
    assert card_words.spoken(
        "equal to the number of instant or sorcery cards you own in exile plus the number"
        " of instant and sorcery cards in your graveyard."
    ) == card_words.spoken(
        "equal to the total number of instant and sorcery cards you own in exile and in"
        " your graveyard."
    )


def test_you_may_reveal_up_to_some_cards_is_revealing_up_to_them() -> None:
    assert card_words.spoken(
        "you may reveal up to two creature cards from among them and put them into your hand."
    ) == card_words.spoken(
        "reveal up to two creature cards from among them and put them into your hand."
    )
    # An offer with no number of cards to choose keeps its words.
    assert card_words.spoken("you may reveal a card.") != card_words.spoken(
        "reveal a card."
    )


def test_mana_equal_to_the_life_lost_is_mana_for_each_life_lost() -> None:
    assert card_words.spoken(
        "add an amount of {r} equal to the amount of life each opponent lost this turn."
    ) == card_words.spoken(
        "add an amount of {r} equal to the number of 1 life your opponent have lost thi turn."
    )


def test_the_main_phase_as_you_cast_is_casting_during_your_main_phase() -> None:
    assert card_words.spoken(
        "if it's your main phase as you cast ~, draw a card."
    ) == card_words.spoken("if you cast ~ during your main phase, draw a card.")


def test_an_exile_trigger_and_the_life_of_the_damage_dealt_are_phrasing() -> None:
    assert card_words.spoken(
        "when ~ dies or is put into exile from the battlefield, draw a card."
    ) == card_words.spoken("when ~ dies or is put into exile, draw a card.")
    assert card_words.spoken(
        "you gain life equal to the damage dealt this way."
    ) == card_words.spoken("you gain that much life.")


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "Search your library for up to X basic land cards, where X is your life total.",
            "Search your library for X basic land cards, where X is your life total.",
        ),
        (
            "You may put a -1/-1 counter on target creature for each -1/-1 counter on ~.",
            "You may put ~'s -1/-1 counters on target creature.",
        ),
    ],
)
def test_a_search_of_up_to_x_basics_and_a_counter_for_each_are_phrasing(
    oracle: str, rendered: str
) -> None:
    assert card_words.difference(compared(oracle, rendered)).same


def test_up_to_x_cards_of_no_stated_quality_is_not_x_cards() -> None:
    diff = compared(
        "Search your library for up to X cards.", "Search your library for X cards."
    )
    assert not card_words.difference(diff).same


def test_a_counter_for_each_of_another_kind_is_not_the_source_counters() -> None:
    diff = compared(
        "You may put a +1/+1 counter on target creature for each -1/-1 counter on ~.",
        "You may put ~'s +1/+1 counters on target creature.",
    )
    assert not card_words.difference(diff).same


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "this spell costs {2} less to cast for each card you've cycled or discarded "
            "this turn.",
            "this spell costs {2} less to cast for each card you've discarded this turn.",
        ),
        (
            "your life total becomes equal to your starting life total.",
            "your life total becomes your starting life total.",
        ),
    ],
)
def test_cycled_cards_are_discarded_and_a_total_equal_to_a_number_is_it(
    oracle: str, rendered: str
) -> None:
    assert card_words.spoken(oracle) == card_words.spoken(rendered)


def test_the_greatest_or_tied_for_it_is_at_least_the_greatest() -> None:
    oracle = (
        "draw a card if you control the creature with the greatest power or tied for "
        "the greatest power."
    )
    rendered = (
        "draw a card if you control a creature with power greater than or equal to "
        "the greatest power among creatures."
    )
    assert card_words.spoken(oracle) == card_words.spoken(rendered)
    least = rendered.replace("greater than or equal to", "less than or equal to")
    assert card_words.spoken(oracle) != card_words.spoken(least)


def test_a_mana_value_limit_includes_the_creatures_power() -> None:
    oracle = (
        "Cast target card with mana value less than or equal to this creature's power "
        "from your graveyard."
    )
    rendered = (
        "Cast target card with mana value X or less from your graveyard, "
        "where X is this creature's power."
    )
    assert card_text.problems({"Bear": compared(oracle, rendered)}, {}, ()) == []
    strict = oracle.replace("less than or equal to", "less than")
    assert card_text.problems({"Bear": compared(strict, rendered)}, {}, ())


def test_a_casting_restriction_and_a_cost_per_life_lost_said_two_ways() -> None:
    oracle = (
        "You can't cast ~ unless an opponent lost life this turn. Creature spells you cast "
        "cost {1} less to cast for each 1 life your opponents have lost this turn."
    )
    rendered = (
        "Cast ~ only if an opponent lost life this turn. Creature spells you cast cost {X} "
        "less to cast, where X is the amount of life each opponent lost this turn."
    )
    assert card_words.difference(compared(oracle, rendered)).same


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "return any number of permanents you own to your hand .",
            "return any number of permanents you own to their owners' hands .",
        ),
        (
            "create two 3/3 green Beast creature tokens . if ~ was kicked , create four of"
            " those tokens instead .",
            "create two 3/3 green Beast creature tokens . if ~ was kicked , create four 3/3"
            " green Beast creature tokens instead .",
        ),
    ],
)
def test_your_own_hand_and_tokens_said_again_are_phrasing(
    oracle: str, rendered: str
) -> None:
    assert card_words.difference(compared(oracle, rendered)).same
    # A different token the second time is a different instruction.
    other = rendered.replace("four 3/3 green", "four 1/1 green").replace(
        "you own", "you control"
    )
    assert not card_words.difference(compared(oracle, other)).same


def test_cycling_or_dying_said_two_ways_has_the_same_words() -> None:
    oracle = (
        "When you cycle ~ and when ~ dies, you may exile target card from a graveyard."
    )
    rendered = "When ~ is cycled or dies, you may exile target card from a graveyard."
    assert card_words.difference(compared(oracle, rendered)).same
    assert not card_words.difference(
        compared(oracle, rendered.replace(" or dies", ""))
    ).same


def test_treefolk_and_kithkin_are_their_own_plurals() -> None:
    assert card_words.spoken("Other Treefolk you control.") == card_words.spoken(
        "Other Treefolks you control."
    )
    assert card_words.spoken("Tap three untapped Kithkin.") == card_words.spoken(
        "Tap three untapped Kithkins."
    )


@pytest.mark.parametrize("kind", ["name", "type", "creature type"])
def test_the_chosen_name_or_type_is_that_name_or_type(kind: str) -> None:
    said = kind.removeprefix("creature ")
    assert card_words.spoken(
        f"exile all cards with the chosen {kind}."
    ) == card_words.spoken(f"exile all cards with that {said}.")


def test_attacked_with_creatures_said_two_ways_has_the_same_words() -> None:
    oracle = (
        "{W}, {T}: You may play the exiled card without paying its mana cost"
        " if you attacked with three or more creatures this turn."
    )
    rendered = (
        "{W}, {T}: If three or more creatures you controlled attacked this turn,"
        " you may play the exiled card without paying its mana cost."
    )
    assert card_words.difference(compared(oracle, rendered)).same
    assert not card_words.difference(
        compared(oracle, rendered.replace("three", "two"))
    ).same


def test_a_pact_upkeep_payment_is_phrasing() -> None:
    oracle = "pay {2}{b}. if you don't, you lose the game."
    rendered = "you lose the game unless you pay {2}{b}."
    assert card_words.spoken(oracle) == card_words.spoken(rendered)


def test_discarding_another_card_of_a_name_is_discarding_a_card_of_that_name() -> None:
    assert card_words.spoken("discard another card named ~.") == card_words.spoken(
        "discard a card named ~."
    )


def test_other_than_a_basic_land_card_is_a_card_that_is_not_one() -> None:
    assert card_words.spoken(
        "choose target card in a graveyard other than a basic land card."
    ) == card_words.spoken(
        "choose target card in a graveyard that isn't a basic land card."
    )


def test_a_card_with_a_time_counter_is_suspended() -> None:
    assert card_words.spoken("activate only if ~ is suspended.") == card_words.spoken(
        "activate only if ~ has a time counter on it."
    )


def test_sacrificing_unless_you_sacrifice_is_a_choice_and_then_the_sacrifice() -> None:
    oracle = "when ~ enters , sacrifice it unless you sacrifice two mountains ."
    assert card_words.spoken(oracle) == card_words.spoken(
        "when ~ enters , you may sacrifice two mountains . if you don't , sacrifice it ."
    )
    assert card_words.spoken(oracle) != card_words.spoken(
        "when ~ enters , you may sacrifice two mountains ."
    )


def test_a_look_that_may_take_a_fitting_card_is_a_choice_from_among_it() -> None:
    assert card_words.spoken(
        "if that card is snow , you may reveal it and put it into your hand ."
    ) == card_words.spoken(
        "you may choose a snow card from among it . reveal it . return it to its owner's hand ."
    )


def test_a_creature_and_its_kin_is_a_choice_among_them() -> None:
    oracle = (
        "enchanted creature and other creatures that share a creature type with it "
        "gain flying ."
    )
    assert card_words.spoken(oracle) == card_words.spoken(
        "permanent among enchanted creature or permanent that shares a creature type "
        "with enchanted creatures gain flying ."
    )
    assert card_words.spoken(oracle) != card_words.spoken(
        "enchanted creature gain flying ."
    )


def test_an_aura_returning_to_the_creature_that_entered() -> None:
    oracle = (
        "you may return ~ from your graveyard to the battlefield attached to that "
        "creature ."
    )
    assert card_words.spoken(oracle) == card_words.spoken(
        "you may return ~ to the battlefield attached to a permanent among it ."
    )


def test_damage_a_creature_would_deal_is_damage_that_would_be_dealt_by_it() -> None:
    assert card_words.spoken(
        "prevent all combat damage it would deal ."
    ) == card_words.spoken("prevent all combat damage that would be dealt by ~ .")
    assert card_words.spoken(
        "prevent all damage a source would deal to you ."
    ) != card_words.spoken("prevent all damage that would be dealt to you .")


def test_a_creature_dealt_damage_this_way_is_it() -> None:
    assert card_words.spoken(
        "if a creature dealt damage this way would die this turn , exile it instead ."
    ) == card_words.spoken("if it would die this turn , exile it instead .")
    assert card_words.spoken(
        "if a creature dealt damage this way gains flying ."
    ) != card_words.spoken("if it gains flying .")


def test_damage_a_player_may_take_to_stop_an_instruction() -> None:
    assert card_words.spoken(
        "any player may have ~ deal 5 damage to them . if no one does , draw a card ."
    ) == card_words.spoken(
        "any player may ~ deals 5 damage to that player . otherwise , draw a card ."
    )
    rendered = (
        "target land's controller may ~ deals 2 damage to that player . otherwise , "
        "destroy it ."
    )
    said = card_words.spoken(
        "destroy target land unless its controller has ~ deal 2 damage to them ."
    )
    assert card_words.instructions(said) == card_words.instructions(
        card_words.spoken(rendered)
    )
    assert "unless" not in card_words.spoken(
        "~ deals 1 damage to target creature unless that creature's controller has ~ "
        "deal 2 damage to them ."
    )


@pytest.mark.parametrize(
    "oracle,rendered,same",
    [
        (
            "If a permanent you controlled left the battlefield this turn, draw a card.",
            "If a permanent left the battlefield under your control this turn, draw a card.",
            True,
        ),
        (
            "If a permanent you controlled left the battlefield this turn, draw a card.",
            "If a permanent entered the battlefield under your control this turn, draw a card.",
            False,
        ),
        (
            "Exile up to one target creature card from a graveyard. If you do, draw a card.",
            "Exile up to one target creature card from a graveyard. If you exiled a card this "
            "way, draw a card.",
            True,
        ),
        (
            "Exile up to one target creature card from a graveyard. If you do, draw a card.",
            "Exile up to one target creature card from a graveyard. If you exiled a creature "
            "this way, draw a card.",
            False,
        ),
        (
            # A token exiled this way is no card.
            "Exile up to one target creature. If you do, draw a card.",
            "Exile up to one target creature. If you exiled a card this way, draw a card.",
            False,
        ),
    ],
)
def test_departures_and_optional_exiles(oracle: str, rendered: str, same: bool) -> None:
    assert (card_words.spoken(oracle) == card_words.spoken(rendered)) is same


def test_when_a_count_of_counters_is_taken_is_phrasing() -> None:
    assert card_words.spoken(
        "where x is the number of verse counters on it as you activate this ability ."
    ) == card_words.spoken("where x is the number of verse counters on ~ .")


def test_the_high_bidder_loses_the_high_bid() -> None:
    oracle = "The high bidder loses life equal to the high bid."
    rendered = "The chosen player loses that much life."
    assert card_words.spoken(oracle) == card_words.spoken(rendered)
