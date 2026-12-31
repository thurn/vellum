import unittest

from vellum_tools.xmage_test_format import Record, problems
from vellum_tools.xmage_test_parse import parse

_CAST = """
        castSpell(1, PhaseStep.PRECOMBAT_MAIN, playerA, "Shock", playerD);
"""


def read(base: str, body: str, members: str = "") -> Record:
    if "execute();" not in body:
        body += "\n        execute();"
    source = (
        f"public class InlineTest extends {base} {{\n{members}\n    @Test\n"
        f"    public void testIt() {{\n{body}\n    }}\n}}\n"
    )
    records = parse(source, "multiplayer/InlineTest.java", lambda name: [name])
    assert len(records) == 1
    assert problems(records[0]) == [], problems(records[0])
    return records[0]


class XmageTestBasesTest(unittest.TestCase):
    def test_four_players_sit_in_the_order_they_take_turns(self) -> None:
        record = read(
            "CardTestMultiPlayerBase",
            _CAST + """
        setLife(playerB, 3);
        setChoice(playerD, "targetPlayer=PlayerB");
        addTarget(playerA, playerD, 2);
        attack(1, playerA, "Bear");
        attack(2, playerD, "Bear", playerA);
""",
        )
        self.assertEqual(record.get("unsupported"), None)
        self.assertEqual(record["seats"], 4)
        # XMage's turns go A, D, C, B.
        self.assertEqual(record.get("actions", [])[0].get("targets"), [{"player": "B"}])
        self.assertEqual(record.get("life"), {"D": 3})
        self.assertEqual(
            record.get("answers"),
            {
                "A": {"targets": [{"player": "B"}, {"player": "B"}]},
                "B": {"choices": [{"player": "D"}]},
            },
        )
        # With no defender, a creature attacks the player to the left.
        self.assertEqual(
            [a.get("defender") for a in record.get("attacks", [])],
            [{"player": "B"}, {"player": "A"}],
        )

    def test_commander_bases_deal_their_life_and_commanders(self) -> None:
        four = read("CardTestCommander4Players", "")
        self.assertEqual(four.get("commander"), True)
        self.assertEqual(four.get("life"), dict.fromkeys("ABCD", 20))
        self.assertEqual(four.get("setup"), None)

        duel = read("CardTestCommanderDuelBase", "")
        self.assertEqual((duel["seats"], duel.get("life")), (2, {"A": 40, "B": 40}))
        self.assertEqual(
            [(s["player"], s["zone"], s["card"]) for s in duel.get("setup", [])],
            [
                ("A", "command", "CommanderDuel.dck"),
                ("B", "command", "CommanderDuel.dck"),
            ],
        )

    def test_a_class_may_choose_its_decks_and_change_nothing_else(self) -> None:
        override = """
    protected Game createNewGameAndPlayers() throws GameException {
        %s
        return super.createNewGameAndPlayers();
    }
"""
        chosen = read(
            "CardTestCommanderDuelBase",
            "",
            override % 'this.deckNameB = "Other.dck";',
        )
        self.assertEqual(
            [s["card"] for s in chosen.get("setup", [])],
            ["CommanderDuel.dck", "Other.dck"],
        )
        other = read("CardTestCommanderDuelBase", "", override % "skipMulligan();")
        self.assertEqual(other.get("unsupported"), ["its own game setup"])

    def test_a_class_may_deal_its_own_game_of_a_free_for_all(self) -> None:
        override = """
    protected Game createNewGameAndPlayers() throws GameException {
        Game game = new FreeForAll(MultiplayerAttackOption.MULTIPLE,
            RangeOfInfluence.%s, MulliganType.GAME_DEFAULT.getMulligan(0), 2, 7);
        playerA = createPlayer(game, "PlayerA");
        playerB = createPlayer(game, "PlayerB");
        playerC = createPlayer(game, "PlayerC");
        playerD = createPlayer(game, "PlayerD");
        return game;
    }
"""
        attack = 'attack(1, playerA, "Bear");'
        record = read("CardTestMultiPlayerBase", attack, override % "ALL")
        self.assertEqual(record.get("life"), dict.fromkeys("ABCD", 2))
        self.assertEqual(record.get("seats"), 4)
        self.assertIsNone(record.get("attacks", [])[0].get("defender"))
        limited = read("CardTestMultiPlayerBase", attack, override % "ONE")
        self.assertEqual(limited.get("unsupported"), ["range of influence"])

    def test_a_helper_is_read_with_its_arguments(self) -> None:
        record = read(
            "CardTestPlayerBase",
            """
        arrange(playerB, "Bear", 2);
        execute();
        this.verify(1);
""",
            """
    private void arrange(TestPlayer who, String card, int copies) {
        addCard(Zone.BATTLEFIELD, who, card, copies);
        lose(who);
    }
    private void lose(TestPlayer who) { setLife(who, 5); }
    private void verify(int lands) {
        assertTappedCount("Forest", false, lands);
    }
""",
        )
        self.assertEqual(record.get("unsupported"), None)
        setup = record.get("setup", [])[0]
        self.assertEqual(
            (setup["player"], setup["card"], setup["count"]), ("B", "Bear", 2)
        )
        self.assertEqual(record.get("life"), {"B": 5})
        self.assertEqual(
            record.get("checks"),
            [{"check": "tapped", "card": "Forest", "value": 1, "not": True}],
        )

    def test_a_helper_that_cannot_be_read_is_named(self) -> None:
        members = """
    private void many() { for (int i = 0; i < 2; i++) { setLife(playerA, i); } }
    private void forever() { forever(); }
    private int two() { return 2; }
"""
        for call, reason in (
            ("many();", "loop"),
            ("forever();", "helper method"),
            ("setLife(playerA, two());", "helper method"),
        ):
            with self.subTest(call):
                record = read("CardTestPlayerBase", call, members)
                self.assertEqual(record.get("unsupported"), [reason])
