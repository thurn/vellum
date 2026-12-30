"""`card render`: each normalization on the Oracle variation it absorbs, the comparison, and the
command on a small fake store with the renderer replaced."""

import argparse
import json
import subprocess
from pathlib import Path

import pytest

from vellum_tools import card, card_store, card_words, render_diff, render_phrases
from vellum_tools.render_diff import Context, Face

PLAIN: Context = Context(())
JACE: Context = render_diff.context_of(
    "Jace, the Mind Sculptor", ["Jace, the Mind Sculptor"]
)


def test_strip_reminder_text_keeps_land_mana_text() -> None:
    text = "Flash (You may cast this spell any time you could cast an instant.)\n({T}: Add {U}.)"
    assert render_diff.strip_reminder_text(text, PLAIN) == "Flash\n{T}: Add {U}."
    text = "({T}: Add {W} or {U}.)\n({T}: Add {W}, {U}, or {G}.)"
    assert (
        render_diff.strip_reminder_text(text, PLAIN)
        == "{T}: Add {W} or {U}.\n{T}: Add {W}, {U}, or {G}."
    )


def test_strip_reminder_text_removes_a_land_creatures_standalone_reminder() -> None:
    text = '(This land is affected by summoning sickness and has "{T}: Add {G}.")'
    assert render_diff.strip_reminder_text(text, PLAIN) == ""


def test_strip_reminder_text_removes_a_reminder_that_breaks_a_line() -> None:
    text = "(As this Saga enters and after your draw\nstep, add a lore counter.)\nDraw."
    assert render_diff.strip_reminder_text(text, PLAIN) == "\nDraw."


def test_unify_self_reference_covers_the_name_its_short_form_and_this_type() -> None:
    text = (
        "Exile Jace, the Mind Sculptor. Jace deals 1 damage. Sacrifice this creature."
    )
    assert render_diff.unify_self_reference(text, JACE) == (
        "Exile ~. ~ deals 1 damage. Sacrifice ~."
    )
    # A longer word that starts with the short name is not the card.
    assert render_diff.unify_self_reference("Jaces", JACE) == "Jaces"
    # Its possessive is, as "this creature's" is.
    assert render_diff.unify_self_reference(
        "Jace's power and this creature's toughness", JACE
    ) == ("~'s power and ~'s toughness")


def test_legendary_epithet_can_be_omitted_from_self_reference() -> None:
    name = "Kara the Smith"
    oracle = [Face(name, "When Kara enters, draw a card.", legendary=True)]
    rendered = [Face(name, "When Kara the Smith enters, draw a card.")]
    assert render_diff.compare(name, oracle, rendered).matches
    assert not render_diff.compare(name, [Face(name, oracle[0].text)], rendered).matches


def test_legendary_name_before_of_can_stand_alone_in_a_self_reference() -> None:
    name = "Kara of Many Paths"
    oracle = [Face(name, "Put a +1/+1 counter on Kara.", legendary=True)]
    rendered = [Face(name, "Put a +1/+1 counter on Kara of Many Paths.")]
    assert render_diff.compare(name, oracle, rendered).matches
    assert not render_diff.compare(name, [Face(name, oracle[0].text)], rendered).matches


def test_legendary_given_name_before_a_hyphenated_name_can_stand_alone() -> None:
    name = "Kara Ibn-Many'Paths"
    oracle = [Face(name, "Whenever Kara attacks, draw a card.", legendary=True)]
    rendered = [Face(name, "Whenever Kara Ibn-Many'Paths attacks, draw a card.")]
    assert render_diff.compare(name, oracle, rendered).matches
    assert not render_diff.compare(name, [Face(name, oracle[0].text)], rendered).matches


def test_legendary_planeswalker_first_name_can_stand_alone() -> None:
    name = "Kara Smith"
    full = "Kara Smith deals 1 damage to any target."
    rendered = [Face(name, "Kara deals 1 damage to any target.")]
    walker = [Face(name, full, legendary=True, planeswalker=True)]
    assert render_diff.compare(name, walker, rendered).matches
    creature = [Face(name, full, legendary=True)]
    assert not render_diff.compare(name, creature, rendered).matches


def test_unify_punctuation_writes_minus_signs_quotes_and_em_dashes_plainly() -> None:
    text = "−3: You get an emblem with “Draw.”\nEvoke — Exile"
    assert render_diff.unify_punctuation(text, PLAIN) == (
        '-3: You get an emblem with "Draw."\nEvoke—Exile'
    )


def test_unify_whitespace_collapses_spaces_and_drops_empty_lines() -> None:
    assert render_diff.unify_whitespace("Flying  \n\n  Draw  a card. ", PLAIN) == (
        "Flying\nDraw a card."
    )


def test_cycle_or_discard_is_discard_and_a_non_mana_if_is_a_that() -> None:
    assert render_diff.unify_cycle_or_discard(
        "Whenever you cycle or discard a card, scry 1.", PLAIN
    ) == ("Whenever you discard a card, scry 1.")
    assert render_diff.unify_not_for_mana(
        "Whenever you activate an ability, if it isn't a mana ability, draw.", PLAIN
    ) == ("Whenever you activate an ability that isn't a mana ability, draw.")


def test_neuter_pronouns_writes_a_character_as_it() -> None:
    text = "Return him under his owner's control. Activate her loyalty abilities. Exile her."
    assert render_diff.neuter_pronouns(text, PLAIN) == (
        "Return it under its owner's control. Activate its loyalty abilities. Exile it."
    )
    returned = "Exile ~, then return her to the battlefield transformed under her owner's control."
    assert render_diff.neuter_pronouns(returned, PLAIN) == (
        "Exile ~, then return it to the battlefield transformed under its owner's control."
    )


def test_neuter_pronouns_reads_a_card_named_for_several_as_one_object() -> None:
    text = "When ~ enters, if they were cast using web-slinging, you gain 3 life."
    assert render_diff.neuter_pronouns(text, PLAIN) == (
        "When ~ enters, if it was cast using web-slinging, you gain 3 life."
    )


def test_unify_nonlegendary_copy_reads_both_exceptions_as_one() -> None:
    short = "Copy that spell, except it isn't legendary."
    for exception in (
        "the copy isn't legendary",
        "it isn't legendary if the spell is legendary",
        "it isn't legendary",
    ):
        text = f"Copy that spell, except {exception}."
        assert render_phrases.unify_nonlegendary_copy(text, PLAIN) == short


def test_put_count_before_duration_only_in_one_bonus() -> None:
    assert render_phrases.put_count_before_duration(
        "It gets +1/+1 until end of turn for each creature you control.", PLAIN
    ) == ("It gets +1/+1 for each creature you control until end of turn.")
    apart = "It gets +1/+1 until end of turn. Draw a card for each creature."
    assert render_phrases.put_count_before_duration(apart, PLAIN) == apart


def test_join_life_and_tokens_says_one_sentence() -> None:
    joined = "You gain 2 life and create a Lander token."
    apart = "You gain 2 life. Create a Lander token."
    assert render_phrases.join_life_and_tokens(apart, PLAIN) == joined
    assert render_phrases.join_life_and_tokens(joined, PLAIN) == joined
    other = "Target player gains 2 life. Create a Lander token."
    assert render_phrases.join_life_and_tokens(other, PLAIN) == other


def test_share_spell_noun_says_spell_once_for_two_kinds() -> None:
    text = "Choose up to one target creature spell or planeswalker spell."
    assert render_diff.share_spell_noun(text, PLAIN) == (
        "Choose up to one target creature or planeswalker spell."
    )
    assert render_diff.share_spell_noun("Counter target spell.", PLAIN) == (
        "Counter target spell."
    )


def test_inline_earthbend_count_preserves_other_uses_of_x() -> None:
    text = "Earthbend X, where X is the number of Forests you control."
    assert render_diff.inline_earthbend_count(text, PLAIN) == (
        "Earthbend the number of Forests you control."
    )
    text += " You gain X life."
    assert render_diff.inline_earthbend_count(text, PLAIN) == text


def test_join_tap_and_counters_says_one_sentence_for_one_target() -> None:
    text = "When ~ enters, tap up to one target creature. Put a stun counter on it."
    assert render_diff.join_tap_and_counters(text, PLAIN) == (
        "When ~ enters, tap up to one target creature and put a stun counter on it."
    )
    # A counter on something else, or after another instruction, stays a sentence of its own.
    for apart in (
        "Tap target creature. Put a +1/+1 counter on ~.",
        "Tap target creature. Draw a card. Put a stun counter on it.",
    ):
        assert render_diff.join_tap_and_counters(apart, PLAIN) == apart


def test_count_one_card_in_graveyard_reads_a_card_as_one_or_more() -> None:
    more = (
        "~ gets +1/+1 as long as there are one or more Lesson cards in your graveyard."
    )
    for one in ("there's a", "there is a"):
        text = f"~ gets +1/+1 as long as {one} Lesson card in your graveyard."
        assert render_diff.count_one_card_in_graveyard(text, PLAIN) == more
    # Two kinds of card, or another zone, is another condition.
    for apart in (
        "If there's a creature card and a land card in your graveyard, draw a card.",
        "If there's a Lesson card in exile, draw a card.",
    ):
        assert render_diff.count_one_card_in_graveyard(apart, PLAIN) == apart


def test_name_lone_attacker_writes_it_for_that_creature() -> None:
    text = "whenever a creature you control attacks alone, that creature gets +1/+1."
    assert render_phrases.name_lone_attacker(text, PLAIN) == (
        "whenever a creature you control attacks alone, it gets +1/+1."
    )
    apart = "whenever a creature you control attacks, that creature gets +1/+1."
    assert render_phrases.name_lone_attacker(apart, PLAIN) == apart


def test_name_card_cast_free_writes_that_card_for_it() -> None:
    text = "You may cast it without paying its mana cost."
    assert render_phrases.name_card_cast_free(text, PLAIN) == (
        "You may cast that card without paying its mana cost."
    )
    # A cast that is paid for, or by another player, is another offer.
    for apart in ("You may cast it.", "They may cast it without paying its mana cost."):
        assert render_phrases.name_card_cast_free(apart, PLAIN) == apart


def test_count_bonus_as_x_says_one_bonus_per_object_one_way() -> None:
    texts = [
        "~ gets +X/+X until end of turn, where X is the number of creatures you control.",
        "~ gets +1/+1 for each creature you control until end of turn.",
        "~ gets +1/+1 until end of turn for each creature you control.",
    ]
    assert len({render_phrases.count_bonus_as_x(text, PLAIN) for text in texts}) == 1
    # Another size, another count or no duration is another bonus.
    for apart in (
        "~ gets +2/+2 until end of turn for each creature you control.",
        "~ gets +1/+1 until end of turn for each land you control.",
        "~ gets +1/+1 for each creature you control.",
    ):
        assert render_phrases.count_bonus_as_x(
            apart, PLAIN
        ) != render_phrases.count_bonus_as_x(texts[0], PLAIN)


def test_sort_mana_choices_puts_a_choice_in_color_order() -> None:
    assert render_diff.sort_mana_choices("{T}: Add {G}, {W}, or {U}.", PLAIN) == (
        "{T}: Add {W}, {U}, or {G}."
    )
    assert render_diff.sort_mana_choices("Add {U} or {W}.", PLAIN) == "Add {W} or {U}."
    # A cost is not a choice.
    assert render_diff.sort_mana_choices("{G}{W}: Draw.", PLAIN) == "{G}{W}: Draw."


def test_unify_mana_symbols_upper_cases_orders_hybrids_and_splits_runs() -> None:
    assert render_diff.unify_mana_symbols("{t}, {U/W}: {2}{W}", PLAIN) == (
        "{T}, {W/U}: {2} {W}"
    )


def test_trail_duration_moves_a_leading_until_end_of_turn_past_a_quoted_ability() -> (
    None
):
    text = (
        'Sacrifice ~: Until end of turn, creatures you control gain "When this creature '
        'dies, draw a card." Draw a card.\nUntil end of turn, ~ gains flying.'
    )
    # The sentence ends with the quoted ability's period, so the duration follows the quote
    # and the sentence after it is untouched.
    assert render_diff.trail_duration(text, PLAIN) == (
        'Sacrifice ~: creatures you control gain "When this creature dies, draw a card." '
        "until end of turn. Draw a card.\n~ gains flying until end of turn."
    )
    unended = "Until end of turn, ~ gains flying"
    assert render_diff.trail_duration(unended, PLAIN) == unended


def test_lower_sentence_starts() -> None:
    text = "Draw a card. A spell costs {1} more. X can't be 0.\n~ gains flying."
    assert render_diff.lower_sentence_starts(text, PLAIN) == (
        "draw a card. a spell costs {1} more. X can't be 0.\n~ gains flying."
    )


def test_join_spell_paragraphs_only_on_a_spell_and_not_keyword_lines() -> None:
    text = "kicker {1}\nreturn target spell to its owner's hand.\ndraw a card."
    spell = Context((), spell=True)
    assert render_diff.join_spell_paragraphs(text, spell) == (
        "kicker {1}\nreturn target spell to its owner's hand. draw a card."
    )
    assert render_diff.join_spell_paragraphs(text, PLAIN) == text


def test_sort_keyword_lines_splits_and_sorts_a_run_of_keywords() -> None:
    text = "vigilance, flying\nflash\n~ deals 1 damage.\ncycling {3}"
    assert render_diff.sort_keyword_lines(text, PLAIN) == (
        "flash\nflying\nvigilance\n~ deals 1 damage.\ncycling {3}"
    )


def test_a_long_line_that_is_no_keyword_line_is_told_apart_at_once() -> None:
    clauses = ", ".join(f"you control exactly {n} lands" for n in range(200))
    text = f"if {clauses}, create a token."
    assert render_diff.sort_keyword_lines(text, PLAIN) == text


def test_compare_matches_through_every_normalization() -> None:
    oracle = [
        Face(
            "Jace, the Mind Sculptor",
            "Flying, vigilance (Reminder.)\n−1: Return him to his owner's hand.",
        )
    ]
    rendered = [
        Face(
            "Jace, the Mind Sculptor",
            "Vigilance\nFlying\n-1: Return it to its owner's hand.",
        )
    ]
    assert render_diff.compare("Jace, the Mind Sculptor", oracle, rendered).matches


def test_token_ability_wording_preserves_the_cost_and_product() -> None:
    card = "Elf"
    oracle = [
        Face(
            card, 'Create a 1/1 creature token. It has "Sacrifice this token: Add {C}."'
        )
    ]
    rendered = 'Create a 1/1 creature token with "Sacrifice ~: Add {C}."'
    assert render_diff.compare(card, oracle, [Face(card, rendered)]).matches
    assert not render_diff.compare(
        card, oracle, [Face(card, rendered.replace("Sacrifice ~", "{T}, Sacrifice ~"))]
    ).matches
    assert not render_diff.compare(
        card, oracle, [Face(card, rendered.replace("{C}", "{W}"))]
    ).matches


def test_unify_turn_history_writes_one_tense_for_this_turn() -> None:
    def unified(text: str) -> str:
        return render_diff.unify_turn_history(text, PLAIN)

    assert unified("if you've gained 3 or more life this turn, draw") == (
        "if you gained 3 or more life this turn, draw"
    )
    assert unified("if you drew two or more cards this turn, draw") == (
        "if you've drawn two or more cards this turn, draw"
    )
    assert unified("If you sacrificed one or more permanents this turn, draw") == (
        "If you sacrificed a permanent this turn, draw"
    )
    # Another turn, or an amount, keeps its words.
    for text in ("if you've gained life", "cards you drew this turn"):
        assert unified(text) == text


def test_say_what_self_has_covers_counters_on_the_card_itself() -> None:
    def said(text: str) -> str:
        return render_diff.say_what_self_has(text, PLAIN)

    assert said("if there are four or more quest counters on ~, draw") == (
        "if ~ has four or more quest counters on it, draw"
    )
    for text in ("there are no ki counters on ~", "there are two ki counters on it"):
        assert said(text) == text


def test_trail_condition_moves_it_after_the_effect() -> None:
    def same(leading: str, trailing: str) -> bool:
        return render_diff.compare(
            "Elf", [Face("Elf", leading)], [Face("Elf", trailing)]
        ).matches

    assert same(
        "Flying\nAs long as you control a Bird, ~ gets +2/+0.",
        "Flying\n~ gets +2/+0 as long as you control a Bird.",
    )
    # The pronoun moves to the second mention of the card.
    assert same(
        "As long as ~ is untapped, it's an artifact creature.",
        "~ is an artifact creature as long as it's untapped.",
    )
    # "It" is what the condition named, not the card.
    assert same(
        "As long as enchanted land is red, it has haste.",
        "it has haste as long as enchanted land is red.",
    )


def test_pluralize_each_covers_the_permanents_you_control() -> None:
    def several(text: str) -> str:
        return render_diff.pluralize_each(text, PLAIN)

    assert several("Each land and Ally you control has flying.") == (
        "lands and Allies you control have flying."
    )
    assert several(
        "Each creature you control with a +1/+1 counter on it has reach."
    ) == ("creatures you control with +1/+1 counters on them have reach.")
    assert several(
        "Each creature you control with power 4 or greater can't attack."
    ) == ("creatures you control with power 4 or greater can't attack.")
    assert several('{T}: Each Vampire you control gains "{T}: Draw."') == (
        '{T}: Vampires you control gain "{T}: Draw."'
    )
    assert several(
        "{R}: Each creature you control named ~ gets +1/+0 until end of turn."
    ) == ("{R}: creatures you control named ~ get +1/+0 until end of turn.")
    opponents = "Each creature your opponents control has reach."
    assert several(opponents) == opponents


def test_compare_shows_each_differing_paragraph_as_a_word_diff() -> None:
    oracle = [Face("Elf", "Flying\nWhen this creature enters, you may play it.")]
    rendered = [Face("Elf", "Flying\nWhen this creature enters, you may cast it.")]
    diff = render_diff.compare("Elf", oracle, rendered)
    assert diff.lines == ["Elf: whenever ~ enters , you may [-play-] {+cast+} it ."]
    assert diff.causes == ["'play' -> 'cast'"]
    missing = render_diff.compare("Elf", oracle, [Face("Elf", "Flying")])
    assert missing.lines == ["Elf: [-whenever ~ enters , you may play it .-]"]
    assert render_diff.compare("Elf", oracle, []).causes == ["no rendered face"]


def store(tmp_path: Path) -> card.Sources:
    """A store of two creatures."""

    def creature(name: str, text: str) -> card_store.Json:
        face: card_store.Json = {
            "name": name,
            "type_line": "Creature",
            "oracle_text": text,
        }
        return {"name": name, "faces": [face]}

    cards = [
        creature("Elf", "Flying"),
        creature("Bird", "When this creature enters, draw a card."),
    ]
    path = tmp_path / "store.tsv"
    card_store.write(
        path,
        sorted(card_store.line("card", str(c["name"]), c) for c in cards),
    )
    return card.Sources(path, tmp_path / "vocabulary", tmp_path / "cards")


RENDERED = {
    "Elf": [Face("Elf", "Flying")],
    "Bird": [Face("Bird", "When this creature enters, draw two cards.")],
}


def renderer(names: list[str]) -> render_diff.Rendered:
    return [(n, RENDERED[n]) for n in (names or list(RENDERED))]


def run(tmp_path: Path, *names: str, all: bool = False) -> int:
    args = argparse.Namespace(names=list(names), all=all)
    return render_diff.run(args, store(tmp_path), renderer)


def test_render_prints_the_text_and_its_verdict(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert run(tmp_path, "elf") == 0
    assert capsys.readouterr().out == "== Elf\nElf\nFlying\n-- match\n"
    assert run(tmp_path, "Bird") == 1
    assert "[-a card-] {+two cards+}" in capsys.readouterr().out


def test_render_all_reports_the_match_rate_and_the_causes(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert run(tmp_path, all=True) == 1
    out = capsys.readouterr().out.splitlines()
    assert out[:2] == [
        "1 of 2 cards match their Oracle text",
        "'a card' -> 'two cards': Bird",
    ]


def test_render_refuses_a_stranger_and_no_names(
    tmp_path: Path, capsys: pytest.CaptureFixture[str]
) -> None:
    assert run(tmp_path, "Elk Lord") == 1
    assert "no card named Elk Lord" in capsys.readouterr().err
    assert run(tmp_path) == 1
    assert "--all" in capsys.readouterr().err


def test_parse_reads_one_card_per_line_and_reports_a_failure() -> None:
    line = json.dumps({"name": "Elf", "faces": [{"name": "Elf", "text": "Flying"}]})
    ok = subprocess.CompletedProcess[str]([], 0, line + "\n", "")
    assert render_diff.parse(ok) == [("Elf", [Face("Elf", "Flying")])]
    failed = subprocess.CompletedProcess[str]([], 1, "", 'no card named "Elk"\n')
    assert render_diff.parse(failed) == 'no card named "Elk"'


def test_strip_raid_word_removes_only_the_ability_word() -> None:
    text = "Raid—When ~ enters, draw a card.\nLandfall—Draw a card."
    assert render_diff.strip_raid_word(text, PLAIN) == (
        "When ~ enters, draw a card.\nLandfall—Draw a card."
    )


def test_drop_additional_counter_reads_it_as_a_counter_on_a_card_put_there() -> None:
    text = "Return target creature card from your graveyard to the battlefield with {} +1/+1 counter on it."
    assert render_diff.drop_additional_counter(
        text.format("an additional"), PLAIN
    ) == text.format("a")
    # Each other creature "enters with an additional" counter: the renderer says that itself.
    enters = (
        "Each other creature you control enters with an additional +1/+1 counter on it."
    )
    assert render_diff.drop_additional_counter(enters, PLAIN) == enters


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "It gets -1/-1 for each Desert.",
            "It gets an additional -1/-1 for each Desert.",
        ),
        ("Return it to the battlefield.", "Return that card to the battlefield."),
        ("If it's a land card, draw.", "If it was a land card, draw."),
        (
            "You may cast it until the end of your next turn.",
            "Until the end of your next turn, you may cast that card.",
        ),
        (
            "Whenever a player attacks with three or more creatures, draw a card.",
            "Whenever three or more creatures attack, draw a card.",
        ),
        (
            "It deals 3 damage to each of your opponents.",
            "It deals 3 damage to each opponent.",
        ),
        ("You've gained 5 or more life.", "You gained 5 or more life."),
        (
            "Put a flying counter on it. It's a Spirit in addition to its other types.",
            "Put a flying counter on it. It becomes a Spirit in addition to its other types.",
        ),
        (
            "~ costs {1} less to cast for each 1 life your opponent have lost thi turn.",
            "~ costs {X} less to cast, where X is the amount of life each opponent lost "
            "this turn.",
        ),
        (
            "Exile target card in a graveyard that was put there from anywhere this turn.",
            "Exile target card in a graveyard that was put there this turn.",
        ),
        (
            "Target land becomes a 5/5 green Plant Boar creature with haste.",
            "Target land has base power and toughness 5/5, becomes green, gains haste, "
            "becomes a creature in addition to its other types, and becomes a Plant Boar "
            "in addition to its other types.",
        ),
        (
            "Each player loses half their life, then discards half the cards in their hand, then sacrifices half the creatures they control of their choice. Round up each time.",
            "Each player loses half their life, rounded up, then discards half the cards in their hand, rounded up, then sacrifices half the creatures they control of their choice, rounded up.",
        ),
        (
            "Each player loses half their life, then discards half the cards in their hand, then sacrifices half the creatures they control of their choice. Round down each time.",
            "Each player loses half their life, rounded down, then discards half the cards in their hand, rounded down, then sacrifices half the creatures they control of their choice, rounded down.",
        ),
        (
            "~ deals damage equal to the number of cards that player has drawn this turn.",
            "~ deals damage equal to the number of cards that player drew this turn.",
        ),
        (
            "~ deals damage equal to the number of cards they've drawn this turn.",
            "~ deals damage equal to the number of cards they drew this turn.",
        ),
        (
            "At the beginning of the first upkeep, each opponent mills seven cards.",
            "At the beginning of the next upkeep, each opponent mills seven cards.",
        ),
        (
            "~ has infect as long as an opponent is poisoned.",
            "~ has infect as long as the greatest the number of your poison counters among each opponent is at least 1.",
        ),
    ],
)
def test_phrases_oracle_uses_both_ways_read_alike(oracle: str, rendered: str) -> None:
    assert card_words.spoken(oracle) == card_words.spoken(rendered)


def test_a_two_word_vote_tie_and_a_planeswalk_without_a_deck_read_alike() -> None:
    oracle = (
        "Draw a card.\nWill of the Planeswalkers — If planeswalk gets more votes, "
        "planeswalk. If chaos gets more votes or the vote is tied, chaos ensues."
    )
    rendered = (
        "Draw a card. If planeswalk gets more votes, you may planeswalk. "
        "Otherwise, chaos ensues."
    )
    assert card_words.spoken(oracle.replace("\n", " ")) == card_words.spoken(rendered)


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "Exile target permanent other than ~.",
            "Exile another target permanent.",
        ),
        (
            "Activate only if you had a creature enter the battlefield under your control "
            "this turn.",
            "Activate only if a creature entered the battlefield under your control this turn.",
        ),
        (
            "Each opponent loses 1 life for each Spider you control.",
            "Each opponent loses life equal to the number of Spiders you control.",
        ),
        (
            "You may gain life equal to the number of Allies you control.",
            "You may gain 1 life for each Ally you control.",
        ),
    ],
)
def test_equivalent_clauses_read_alike(oracle: str, rendered: str) -> None:
    assert card_words.spoken(oracle) == card_words.spoken(rendered)


@pytest.mark.parametrize(
    ("oracle", "rendered"),
    [
        (
            "Exile target permanent other than enchanted creature.",
            "Exile another target permanent.",
        ),
        (
            "Activate only if you had a creature enter the battlefield under your control.",
            "Activate only if a creature entered the battlefield under an opponent's control.",
        ),
        (
            "Each opponent loses 2 life for each Spider you control.",
            "Each opponent loses life equal to the number of Spiders you control.",
        ),
        (
            "Each opponent loses X life and you gain X life, where X is the number of "
            "Shrines you control.",
            "Each opponent loses life equal to the number of Shrines you control and you "
            "gain 1 life for each Shrine you control.",
        ),
        (
            "Each player loses half their life, then discards half the cards in their hand, then sacrifices half the creatures they control of their choice. Round up each time.",
            "Each player loses half their life, rounded up, then discards half the cards in their hand, rounded down, then sacrifices half the creatures they control of their choice, rounded up.",
        ),
        (
            "Each player loses half their life, then discards half the cards in their hand, then sacrifices half the creatures they control of their choice. Round up each time.",
            "Each player loses half their life, rounded up, then discards half the cards in their hand, then sacrifices half the creatures they control of their choice, rounded up.",
        ),
    ],
)
def test_near_miss_clauses_stay_apart(oracle: str, rendered: str) -> None:
    assert card_words.spoken(oracle) != card_words.spoken(rendered)


SUPPORTED = "put a +1/+1 counter on each of up to"


@pytest.mark.parametrize(
    ("oracle", "rendered", "spell"),
    [
        (
            "Support 2.",
            f"{SUPPORTED.capitalize()} two target creatures.",
            True,
        ),
        (
            "When ~ enters, support 6.",
            f"When ~ enters, {SUPPORTED} six other target creatures.",
            False,
        ),
        (
            "{4}{G}{W}: Support 3.",
            f"{{4}}{{G}}{{W}}: {SUPPORTED.capitalize()} three other target creatures.",
            False,
        ),
        (
            "Support 2.\nDraw a card.",
            f"{SUPPORTED.capitalize()} two target creatures.\nDraw a card.",
            True,
        ),
        (
            "Support 2.\nUntap target creature.",
            f"{SUPPORTED.capitalize()} two target creatures. Untap target creature.",
            True,
        ),
    ],
)
def test_support_is_the_counters_it_stands_for(
    oracle: str, rendered: str, spell: bool
) -> None:
    name = "Kara's Aid"
    faces = [Face(name, rendered, spell=spell)]
    assert render_diff.compare(name, [Face(name, oracle, spell=spell)], faces).matches


@pytest.mark.parametrize(
    ("rendered", "spell"),
    [
        # A permanent can't support itself, and a spell has no self to leave out.
        (f"{SUPPORTED.capitalize()} two target creatures.", False),
        (f"{SUPPORTED.capitalize()} two other target creatures.", True),
        (f"{SUPPORTED.capitalize()} three target creatures.", True),
    ],
)
def test_support_still_differs_from_other_counters(rendered: str, spell: bool) -> None:
    name = "Kara's Aid"
    oracle = [Face(name, "Support 2.", spell=spell)]
    assert not render_diff.compare(
        name, oracle, [Face(name, rendered, spell=spell)]
    ).matches


@pytest.mark.parametrize(
    ("oracle", "counterexample"),
    [
        (
            "It deals damage to each other creature and each opponent.",
            "It deals damage to each other and each opponent.",
        ),
        (
            "Spend this mana only to cast an Elf creature spell.",
            "Spend this mana only to cast an Elf spell.",
        ),
        (
            "Enchanted creature gets +2/+1, has haste, and attacks each combat if able.",
            "Enchanted creature gets +2/+1 and has haste.",
        ),
        (
            "You draw cards equal to its power and you gain life equal to its toughness.",
            "You draw cards equal to its power and you gain life equal to its power.",
        ),
        (
            "Those creatures also gain vigilance until end of turn.",
            "Creatures you control gain vigilance until end of turn.",
        ),
        (
            "That creature enters with two additional +1/+1 counters on it.",
            "That creature enters with a +1/+1 counter on it.",
        ),
        (
            "Kara also deals X damage to that creature's controller.",
            "Kara also deals X damage to that creature.",
        ),
        (
            "As long as you control five or more enchantments, each other non-Aura "
            "enchantment you control is a creature with power and toughness each equal "
            "to its mana value.",
            "As long as you control five or more enchantments, each other non-Aura "
            "enchantment is a creature with power and toughness each equal to its "
            "mana value.",
        ),
        (
            "You may search your library for an Aura card.",
            "You may search your library for an enchantment card.",
        ),
    ],
)
def test_a_missing_participant_or_quantity_still_differs(
    oracle: str, counterexample: str
) -> None:
    name = "Kara's Aid"
    faces = [Face(name, oracle, spell=True)]
    assert render_diff.compare(name, faces, faces).matches
    assert not render_diff.compare(
        name, faces, [Face(name, counterexample, spell=True)]
    ).matches


def test_a_card_revealed_to_pay_is_the_chosen_creature_or_card() -> None:
    cost = "As an additional cost to cast this spell, reveal a creature card from your hand. "
    oracle = cost + "You gain life equal to the revealed card's mana value."
    rendered = cost + "You gain life equal to the chosen creature or card's mana value."
    assert card_words.spoken(oracle) == card_words.spoken(rendered)
    assert card_words.spoken(oracle) != card_words.spoken(
        "You gain life equal to the chosen creature or card's mana value."
    )


def test_playing_lands_and_casting_spells_from_among_cards_is_playing_cards() -> None:
    oracle = "You may play lands and cast spells from among those cards."
    assert card_words.spoken(oracle) == card_words.spoken("You may play cards.")
    assert card_words.spoken(oracle) != card_words.spoken("You may cast spells.")


def test_loyalty_costs_lose_their_brackets_in_a_quoted_ability_too() -> None:
    said = 'Planeswalkers you control have "[+2]: You gain 1 life."\n[-3]: Draw a card.'
    assert render_diff.strip_loyalty_brackets(said, PLAIN) == (
        'Planeswalkers you control have "+2: You gain 1 life."\n-3: Draw a card.'
    )


def test_the_sacrificed_creatures_power_matches_that_creatures_power() -> None:
    cost = "{B}, {T}, Sacrifice another creature: "
    oracle = (
        cost
        + "Create X 2/2 black Zombie creature tokens, where X is the sacrificed creature's power."
    )
    rendered = (
        cost
        + "Create X 2/2 black Zombie creature tokens, where X is that creature's power."
    )
    assert card_words.spoken(oracle) == card_words.spoken(rendered)
    assert card_words.spoken(oracle) != card_words.spoken(
        cost + "Create X 2/2 black Zombie creature tokens, where X is your power."
    )


def test_drop_choice_of_counter_keeps_the_kinds_offered() -> None:
    name = "Trainer"
    oracle = [Face(name, "Put your choice of a reach or haste counter on it.")]
    assert render_diff.compare(
        name, oracle, [Face(name, "Put a reach or haste counter on it.")]
    ).matches
    assert not render_diff.compare(
        name, oracle, [Face(name, "Put a reach or menace counter on it.")]
    ).matches


def test_unify_not_a_subtype_keeps_the_subtype_left_out() -> None:
    name = "Clergy"
    oracle = [Face(name, "Target Vampire that isn't a Demon gains flying.")]
    assert render_diff.compare(
        name, oracle, [Face(name, "Target non-Demon Vampire gains flying.")]
    ).matches
    for other in ("Target non-Elf Vampire", "Target Vampire"):
        assert not render_diff.compare(
            name, oracle, [Face(name, f"{other} gains flying.")]
        ).matches
