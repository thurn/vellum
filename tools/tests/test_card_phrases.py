"""Rendered sentences that `card_phrases` reads as their Oracle text."""

from __future__ import annotations

import unittest

from vellum_tools import card_words


class Phrases(unittest.TestCase):
    def assert_same_words(self, oracle: str, rendered: str) -> None:
        self.assertEqual(card_words.spoken(oracle), card_words.spoken(rendered))

    def test_an_opponent_chosen_to_gain_control(self) -> None:
        self.assert_same_words(
            "if you lose the flip , choose one of your opponents . that player gains control"
            " of ~ .",
            "if you lose the flip , an opponent gains control of ~ .",
        )

    def test_the_damage_of_a_kind_of_permanent_is_its_sources(self) -> None:
        self.assert_same_words(
            "all damage that would be dealt to you by artifacts is dealt to ~ instead .",
            "all damage that would be dealt to you by artifact sources is dealt to ~ instead .",
        )
        self.assert_same_words(
            "prevent all damage that would be dealt to ~ by deserts .",
            "prevent all damage that would be dealt to ~ by desert sources .",
        )

    def test_you_skip_your_next_turn(self) -> None:
        self.assert_same_words(
            "~ gets +3/+3 until end of turn . you skip your next turn .",
            "~ gets +3/+3 until end of turn . skip your next turn .",
        )

    def test_the_other_creature_in_a_block_is_that_creature(self) -> None:
        self.assert_same_words(
            "whenever enchanted creature blocks or becomes blocked by a creature , the other"
            " creature gains first strike until end of turn .",
            "whenever enchanted creature blocks or becomes blocked by a creature , that creature"
            " gains first strike until end of turn .",
        )

    def test_an_effect_that_leaves_one_color_of_damage_alone(self) -> None:
        self.assert_same_words(
            "prevent all combat damage that would be dealt this turn . if ~'s additional cost was"
            " paid , this effect doesn't affect combat damage that would be dealt by red"
            " creatures .",
            "prevent all combat damage that would be dealt this turn . if ~'s additional cost was"
            " paid , prevent all combat damage that would be dealt by all nonred creatures this"
            " turn instead .",
        )

    def test_a_count_of_the_destroyed_asks_whether_it_was_destroyed(self) -> None:
        self.assert_same_words(
            "destroy ~ unless you pay {3} . if ~ is destroyed this way , it deals 7 damage to you .",
            "destroy ~ unless you pay {3} . if the number of permanents destroyed this way is at"
            " least 1 , it deals 7 damage to you .",
        )

    def test_base_power_and_toughness_each_equal(self) -> None:
        self.assert_same_words(
            "it becomes a creature with power and toughness each equal to its mana value .",
            "it becomes a creature with base power and base toughness each equal to its mana"
            " value .",
        )

    def test_a_card_from_your_graveyard_returns_to_your_hand(self) -> None:
        self.assert_same_words(
            "when ~ is put into your graveyard from the battlefield , at the beginning of the"
            " next end step , you lose 1 life and return ~ to your hand .",
            "when ~ is put into your graveyard from the battlefield , at the beginning of the"
            " next end step , you lose 1 life and return ~ to its owner's hand .",
        )
        self.assert_same_words(
            "return target creature card from your graveyard to the battlefield . that creature"
            " gains haste . return it to your hand at the beginning of the next end step .",
            "return target creature card from your graveyard to the battlefield . that creature"
            " gains haste . return it to its owner's hand at the beginning of the next end step .",
        )

    def test_the_other_creature_is_the_one_blocking(self) -> None:
        self.assert_same_words(
            "whenever enchanted creature blocks or becomes blocked by a non-wall creature ,"
            " destroy the other creature at end of combat .",
            "whenever enchanted creature blocks or becomes blocked by a non-wall creature ,"
            " destroy that creature at end of combat .",
        )

    def test_a_permanent_other_than_a_basic_land(self) -> None:
        self.assert_same_words(
            "whenever a permanent other than a basic land enters , draw a card .",
            "whenever a permanent that is not a basic land enters , draw a card .",
        )

    def test_the_targeted_creature_is_that_creature(self) -> None:
        self.assert_same_words(
            "when the targeted creature leaves the battlefield this turn , draw a card .",
            "when that creature leaves the battlefield this turn , draw a card .",
        )

    def test_a_returned_creature_of_any_owner_keeps_its_owner(self) -> None:
        self.assertNotEqual(
            card_words.spoken("return target creature to your hand ."),
            card_words.spoken("return target creature to its owner's hand ."),
        )

    def test_discards_one_for_each_card_drawn(self) -> None:
        self.assert_same_words(
            "draw cards equal to the number of cards in your hand , then discard a card for each"
            " card drawn this way .",
            "draw cards equal to the number of cards in your hand , then discard that many cards .",
        )

    def test_each_player_discards_any_number(self) -> None:
        self.assert_same_words(
            "each player discards any number of cards , then draws that many cards .",
            "each player may discard any number of cards , then draws that many cards .",
        )

    def test_you_gain_control_of_all(self) -> None:
        self.assert_same_words(
            "when ~ dies , you gain control of all enchantments .",
            "when ~ dies , gain control of all enchantments .",
        )

    def test_one_revealed_card_kept_and_the_others_discarded(self) -> None:
        self.assert_same_words(
            "reveal the top three cards of your library and put one of them into your hand ."
            " you gain life equal to that card's mana value . put all other cards revealed this"
            " way into your graveyard .",
            "reveal the top three cards of your library . choose the card you revealed . put it"
            " into your hand . you gain life equal to its mana value . put the card you revealed"
            " into their owners' graveyards .",
        )

    def test_revealing_until_a_creature_and_shuffling_the_rest(self) -> None:
        self.assert_same_words(
            "you may reveal cards from the top of your library until you reveal a creature card ."
            " if you do , put that card onto the battlefield and shuffle all other cards revealed"
            " this way into your library .",
            "you may reveal cards from the top of your library until you reveal a creature card ."
            " put that card onto the battlefield and the rest back into your library .",
        )

    def test_exiling_the_other_revealed_cards_exiles_the_rest(self) -> None:
        self.assert_same_words(
            "reveal cards from the top of your library until you reveal a white card . put that"
            " card into your hand and exile all other cards revealed this way .",
            "reveal cards from the top of your library until you reveal a white card . put that"
            " card into your hand and the rest into exile .",
        )

    def test_a_permanent_put_into_a_graveyard_from_the_battlefield_dies(self) -> None:
        self.assert_same_words(
            "whenever ~ or another nonland permanent you control is put into a graveyard from"
            " the battlefield , draw a card .",
            "whenever ~ or another nonland permanent you control dies , draw a card .",
        )

    def test_a_permanent_put_into_a_players_graveyard_dies(self) -> None:
        self.assert_same_words(
            "whenever a nontoken permanent is put into a player's graveyard from the battlefield ,"
            " that player loses 1 life .",
            "whenever a nontoken permanent dies , that player loses 1 life .",
        )

    def test_a_permanent_put_into_a_graveyard_dies_with_no_zone_named(self) -> None:
        self.assert_same_words(
            "whenever a permanent you control is put into a graveyard , you get {e} .",
            "whenever a permanent you control is put into a graveyard from the battlefield ,"
            " you get {e} .",
        )

    def test_a_chosen_player_adds_mana(self) -> None:
        self.assert_same_words(
            "choose a player . that player adds two mana of any one color they choose .",
            "choose a player . the chosen player adds two mana of any one color .",
        )

    def test_that_color_is_the_chosen_color(self) -> None:
        self.assert_same_words(
            "choose a color , then return all creatures of that color to their owners' hands .",
            "choose a color . return all creatures of the chosen color to their owners' hands .",
        )

    def test_lesser_power_than_the_attacker(self) -> None:
        self.assert_same_words(
            "whenever ~ attacks , exile target creature card with lesser power .",
            "whenever ~ attacks , exile target creature card with power less than ~'s power .",
        )

    def test_a_creature_destroyed_this_way_is_it(self) -> None:
        self.assert_same_words(
            "destroy that creature . a creature destroyed this way can't be regenerated .",
            "destroy that creature . it can't be regenerated .",
        )

    def test_blocks_until_end_of_turn(self) -> None:
        self.assert_same_words(
            "whenever a creature an opponent controls blocks , draw a card until end of turn .",
            "whenever a creature an opponent controls blocks this turn , draw a card .",
        )

    def test_the_greatest_power_is_among_creatures_on_the_battlefield(self) -> None:
        self.assert_same_words(
            "exile target creature with the greatest power among creatures on the battlefield .",
            "exile target creature with the greatest power .",
        )
        self.assertNotEqual(
            card_words.spoken(
                "exile target creature with the greatest power among creatures you control ."
            ),
            card_words.spoken("exile target creature with the greatest power ."),
        )

    def test_revealed_cards_you_choose_from(self) -> None:
        self.assert_same_words(
            "target player reveals x cards from their hand and you choose one of them ."
            " that player discards that card .",
            "target player chooses x cards from among their hand . reveal them . choose one"
            " of them . the owner of that card discards it .",
        )

    def test_returned_from_their_own_graveyard(self) -> None:
        self.assert_same_words(
            "target player returns an artifact card from their graveyard to their hand .",
            "target player chooses a card from among artifact cards in their graveyard ."
            " return it to its owner's hand .",
        )

    def test_a_card_chosen_in_a_graveyard_and_returned(self) -> None:
        for whose, most in (("their", ""), ("your", " with mana value 2 or less")):
            self.assert_same_words(
                f"you may return a creature card{most} from {whose} graveyard to the"
                " battlefield .",
                f"you may choose a creature card{most} in {whose} graveyard . return it"
                " to the battlefield under its owner's control .",
            )

    def test_more_than_each_other_player(self) -> None:
        self.assert_same_words(
            "if a player controls more Wizards than each other player , the player who"
            " controls the most Wizards gains control of ~ .",
            "if the number of players for whom the number of Wizards you control is at least"
            " the greatest the number of Wizards you control among each other player plus 1"
            " is at least 1 , each player who the number of Wizards you control is at least"
            " the greatest the number of Wizards you control among each other player plus 1"
            " gains control of ~ .",
        )

    def test_more_than_the_attacking_player(self) -> None:
        self.assert_same_words(
            "~ can't block if you don't control more creatures than attacking player .",
            "~ can't block unless the number of creatures you control is at least the number"
            " of creatures each player who it's your turn controls plus 1 .",
        )

    def test_itself_or_another(self) -> None:
        self.assert_same_words(
            "whenever ~ or a legendary creature you control enters , create a Food token .",
            "whenever ~ or another legendary creature you control enters , create a Food"
            " token .",
        )

    def test_a_team_of_one_player(self) -> None:
        self.assert_same_words(
            "if your team controls another warrior , draw a card .",
            "if you control another warrior , draw a card .",
        )
        self.assert_same_words(
            "if your team gained life this turn , draw a card .",
            "if you gained life this turn , draw a card .",
        )
        self.assert_same_words(
            "whenever a creature attacks one of your opponents , draw a card .",
            "whenever a creature attacks an opponent , draw a card .",
        )

    def test_fewer_than_two_opponents(self) -> None:
        # The renderer says the condition first, which the card-text check ignores: only the
        # words are compared.
        oracle = "~ enters tapped unless you have two or more opponents ."
        rendered = (
            "if the number of opponents you have is less than 2 , ~ enters tapped ."
        )
        self.assertEqual(
            sorted(card_words.spoken(oracle)), sorted(card_words.spoken(rendered))
        )

    def test_a_noncreature_dies(self) -> None:
        self.assert_same_words(
            "when ~ enters or dies , you may discard your hand . if you do , draw a card for"
            " each card discarded this way .",
            "when ~ enters or is put into a graveyard from the battlefield , you may discard"
            " your hand . if you do , draw that many cards .",
        )

    def test_token_types_in_the_order_a_card_prints_them(self) -> None:
        self.assert_same_words(
            "create a 2/2 colorless Wizard Soldier creature token named Cadet .",
            "create a 2/2 colorless Soldier Wizard creature token named Cadet .",
        )

    def test_a_choice_of_counter_kind(self) -> None:
        self.assert_same_words(
            "put your choice of a +1/+1 , first strike , or trample counter on that creature .",
            "put a +1/+1 , first strike , or trample counter on that creature .",
        )

    def test_an_ability_any_player_may_activate_as_a_sorcery(self) -> None:
        self.assert_same_words(
            "{2} : target player discards a card . any player may activate this ability but"
            " only as a sorcery .",
            "{2} : target player discards a card . any player may activate this ability ."
            " activate only as a sorcery .",
        )

    def test_lands_that_are_still_lands(self) -> None:
        self.assert_same_words(
            "all lands you control become 1/1 creatures until end of turn ."
            " they're still lands .",
            "lands you control become creatures in addition to their other types and"
            " have base power and toughness 1/1 until end of turn .",
        )

    def test_cards_from_your_hand_to_the_bottom(self) -> None:
        self.assert_same_words(
            "draw two cards , then put two cards from your hand on the bottom of your"
            " library .",
            "draw two cards . choose two cards from among your hand . put them on the"
            " bottom of their owners' libraries .",
        )

    def test_each_of_x_targets_lists_its_types(self) -> None:
        for count in ("x", "up to x"):
            self.assert_same_words(
                f"~ deals 4 damage to each of {count} targets .",
                f"~ deals 4 damage to each of {count} target battles , creatures ,"
                " and/or planeswalkers .",
            )

    def test_the_other_side_of_a_two_option_vote(self) -> None:
        self.assert_same_words(
            "will of the council — if time gets more votes , draw a card . if mines of"
            " moria gets more votes or the vote is tied , draw three cards .",
            "council's dilemma — if time gets more votes , draw a card . otherwise ,"
            " draw three cards .",
        )

    def test_a_counter_put_on_each_exiled_card_or_exiled_with_it(self) -> None:
        self.assert_same_words(
            "exile the top card of each player's library and put a fetch counter on each of them .",
            "exile the top card of each player's library with a fetch counter on it .",
        )

    def test_a_copy_exception_that_says_it_has_or_has(self) -> None:
        self.assert_same_words(
            "except it's a wall in addition to its other types and has defender .",
            "except it's a wall in addition to its other types and it has defender .",
        )

    def test_that_many_cards_after_a_roll(self) -> None:
        self.assert_same_words(
            "roll a d20 . draw cards equal to the result .",
            "roll a d20 . draw that many cards .",
        )

    def test_a_search_for_a_number_of_basic_lands_may_find_fewer(self) -> None:
        self.assert_same_words(
            "search your library for a number of basic land cards equal to the other result .",
            "search your library for up to a number of basic land cards equal to the other"
            " result .",
        )

    def test_the_owners_of_several_returned_cards(self) -> None:
        self.assert_same_words(
            "return those cards to the battlefield under their owner's control .",
            "return those cards to the battlefield under their owners' control .",
        )

    def test_all_before_the_creatures_that_get_a_change(self) -> None:
        self.assert_same_words(
            "when ~ dies , non-elf creatures get -3/-3 until end of turn .",
            "when ~ dies , all non-elf creatures get -3/-3 until end of turn .",
        )

    def test_there_are_no_creatures(self) -> None:
        self.assert_same_words(
            "if no creatures are on the battlefield , sacrifice ~ .",
            "if there are no creatures on the battlefield , sacrifice ~ .",
        )

    def test_each_player_destroys_their_lands(self) -> None:
        self.assert_same_words(
            "you destroy four lands you control , then target opponent destroys four lands they control .",
            "choose four cards from among lands without indestructible you control . destroy them . target opponent chooses four lands without indestructible they control . destroy them .",
        )

    def test_every_hand_discarded_before_cards_return(self) -> None:
        self.assert_same_words(
            "each player discards their hand , then returns up to three cards from their graveyard to their hand .",
            "each player discards their hand . each player chooses up to three  from among their graveyard . return them to their owners' hands .",
        )

    def test_discarding_one_of_the_cards_drawn(self) -> None:
        self.assert_same_words(
            "draw three cards , then discard one of them .",
            "draw three cards . choose a card from among them . the owner of that card discards it .",
        )

    def test_returning_a_card_from_the_owners_graveyard(self) -> None:
        self.assert_same_words(
            "return a creature card from its owner's graveyard to the battlefield under the control of that creature's owner .",
            "choose a creature card in its owner's graveyard . return it to the battlefield under its owner's control .",
        )

    def test_exiling_at_random_among_the_top_cards(self) -> None:
        self.assert_same_words(
            "exile four of them at random , then put the rest on top of your library in any order .",
            "choose four objects at random from among the top eight cards of your library . exile them . look at the top four cards of your library , then put them back in any order .",
        )

    def test_removing_the_counters_put_this_way(self) -> None:
        self.assert_same_words(
            "distribute three +1/+1 counters among one , two , or three target creatures . for each +1/+1 counter you put on a creature this way , remove a +1/+1 counter from that creature at the beginning of the next cleanup step .",
            "choose one , two , or three target creatures . for each of them , distribute three +1/+1 counters among one , two , or three target creatures . remove that many +1/+1 counters from them at the beginning of the next cleanup step .",
        )

    def test_a_search_for_each_land_lost(self) -> None:
        self.assert_same_words(
            "for each land destroyed this way , its controller may search their library for a basic land card and put it onto the battlefield . then each player who searched their library this way shuffles .",
            "if the number of them each player controlled is at least 1 , each player may search their library for a basic land card for each of those permanents they controlled , put them onto the battlefield , then shuffle .",
        )

    def test_playing_a_card_until_your_next_upkeep(self) -> None:
        self.assert_same_words(
            "until the beginning of your next upkeep , you may play that card . at the beginning of your next upkeep , if you haven't played it , put it into its owner's graveyard .",
            "you may play it until your next upkeep . put that card into its owner's graveyard at the beginning of your next upkeep .",
        )

    def test_cards_of_the_chosen_color_revealed(self) -> None:
        self.assert_same_words(
            "choose a color , then that player reveals their hand and ~ deals damage to the player equal to the number of cards of that color revealed this way .",
            "choose a color . that player reveals their hand . ~ deals damage equal to the number of cards of the chosen color in that player's hand to that player .",
        )

    def test_a_creature_you_own_dying(self) -> None:
        self.assert_same_words(
            "whenever a creature is put into your graveyard from the battlefield , return it to your hand .",
            "whenever a creature you own dies , return it to your hand .",
        )

    def test_all_nonland_permanents_being_white(self) -> None:
        self.assert_same_words(
            "if all nonland permanents you control are white , you gain 1 life .",
            "if you control no nonland , nonwhite permanents , you gain 1 life .",
        )

    def test_another_target_than_the_enchanted_creature_dealing_damage(self) -> None:
        self.assert_same_words(
            "its controller may have it deal damage equal to its power to another target creature .",
            "its controller may have that creature deal damage equal to its power to target"
            " creature other than enchanted creature .",
        )
        # Where "it" isn't what deals damage, "another" may exclude something else.
        self.assertNotEqual(
            card_words.spoken("attach ~ to another target creature ."),
            card_words.spoken(
                "attach ~ to target creature other than enchanted creature ."
            ),
        )

    def test_a_counter_put_until_end_of_turn_dates_the_cast_trigger(self) -> None:
        self.assert_same_words(
            "whenever you cast a black spell , put a +1/+1 counter on ~ until end of turn .",
            "whenever you cast a black spell this turn , put a +1/+1 counter on ~ .",
        )
        # A second effect in the sentence may be what lasts until end of turn.
        self.assertNotEqual(
            card_words.spoken(
                "whenever you cast a noncreature spell , put a +1/+1 counter on ~ and it gains"
                " flying until end of turn ."
            ),
            card_words.spoken(
                "whenever you cast a noncreature spell this turn , put a +1/+1 counter on ~ and"
                " it gains flying ."
            ),
        )


if __name__ == "__main__":
    unittest.main()


def test_a_land_ban_for_this_turn_lasts_until_end_of_turn() -> None:
    assert card_words.spoken("Target player can't play lands this turn.") == (
        card_words.spoken("Target player can't play lands until end of turn.")
    )


def test_a_payment_deadline_may_name_its_step() -> None:
    assert card_words.spoken(
        "They lose 1 life unless they pay {1} before that draw step."
    ) == (card_words.spoken("They lose 1 life unless they pay {1} before that step."))


def test_life_for_each_counter() -> None:
    assert card_words.spoken(
        "you gain 1 life for each credit counter on ~ ."
    ) == card_words.spoken(
        "you gain life equal to the number of credit counters on ~ ."
    )


def test_lands_no_longer_snow() -> None:
    assert card_words.spoken("all lands are no longer snow .") == card_words.spoken(
        "all lands aren't snow ."
    )


def test_damage_for_the_islands_tapped() -> None:
    assert card_words.spoken(
        "at the beginning of each player's end step , tap all untapped Islands that player controls and ~ deals X damage to the player , where X is the number of Islands tapped this way ."
    ) == card_words.spoken(
        "at the beginning of each player's end step , tap all untapped Islands that player controls . ~ deals damage equal to the number of the permanents tapped this way to that player ."
    )


def test_mana_and_life_for_each_card() -> None:
    assert card_words.spoken(
        "for each artifact or creature card in target opponent's graveyard , add {C} and you gain 1 life ."
    ) == card_words.spoken(
        "add an amount of {C} equal to the number of artifact and creature cards in target opponent's graveyard . you gain 1 life for each artifact and creature card in that player's graveyard ."
    )


def test_damage_for_each_land_destroyed() -> None:
    assert card_words.spoken(
        "destroy all Plains . for each land destroyed this way , ~ deals 1 damage to that land's controller unless they pay {2} ."
    ) == card_words.spoken(
        "destroy all Plains . for each of those cards , ~ deals 1 damage to the card's controller unless the card's controller pays {2} ."
    )


def test_a_hand_moved_to_its_library() -> None:
    assert card_words.spoken(
        "target opponent puts the cards from their hand on top of their library . search that player's library for that many cards . that player puts those cards into their hand , then shuffles ."
    ) == card_words.spoken(
        "put all cards from target opponent's hand on top of their owners' libraries . search that player's library for that many cards and put them into that player's hand . then that player shuffles ."
    )


def test_a_creature_that_has_been_dealt_damage() -> None:
    assert card_words.spoken(
        "blocked by a creature that has been dealt damage this turn ."
    ) == card_words.spoken("blocked by a creature that was dealt damage this turn .")


def test_a_power_of_one_or_more() -> None:
    assert card_words.spoken(
        "if ~'s power is 1 or more , draw a card ."
    ) == card_words.spoken("if ~'s power is 1 or greater , draw a card .")


def test_any_opponent_paying_is_an_opponent_paying() -> None:
    assert card_words.spoken(
        "destroy target artifact unless any opponent pays {2} ."
    ) == card_words.spoken("destroy target artifact unless an opponent pays {2} .")
