"""Rendered sentences that `card_phrases` reads as their Oracle text."""

from __future__ import annotations

import unittest

from vellum_tools import card_words


class Phrases(unittest.TestCase):
    def assert_same_words(self, oracle: str, rendered: str) -> None:
        self.assertEqual(card_words.spoken(oracle), card_words.spoken(rendered))

    def test_revealed_cards_you_choose_from(self) -> None:
        self.assert_same_words(
            "target player reveals x cards from their hand and you choose one of them ."
            " that player discards that card .",
            "target player chooses x cards from among their hand . reveal them . choose one"
            " of them . the owner of that card discards it .",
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


if __name__ == "__main__":
    unittest.main()
