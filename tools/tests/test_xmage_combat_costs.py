"""XMage asks once for each permanent whose cost to attack or to block applies."""

from vellum_tools.card_facts import Json
from vellum_tools.xmage_combat_costs import (
    ATTACK_COST_ON,
    RETURN_COST,
    attached_combat_costs,
    attack_costs,
    block_costs,
    block_costs_this_turn,
    costs_against,
    granted_combat_costs,
    lasting_attack_costs,
    next_paid,
    own_combat_costs,
    starts_with_counters,
    returns_to_attack,
)

ANGEL = (
    "Flying\nAs long as this creature is untapped, creatures can't attack you or planeswalkers "
    "you control unless their controller pays {1} for each of those creatures.\nAs long as this "
    "creature is attacking, creatures can't block unless their controller pays {1} for each of "
    "those creatures."
)
ORACLE: dict[str, str] = {
    "Angel": ANGEL,
    "Tax": "Creatures can't attack you unless their controller pays {2} for each creature they "
    "control that's attacking you.",
}


def test_a_planeswalker_costs_only_what_names_it() -> None:
    field: list[Json] = [{"card": "Angel"}, {"card": "Tax"}, {"card": "Bear"}]
    assert attack_costs(ORACLE, field, planeswalker=False) == 2
    assert attack_costs(ORACLE, field, planeswalker=True) == 1


def test_a_cost_of_planeswalkers_alone_leaves_the_player_free() -> None:
    oracle = {
        "Keeper": "Creatures can't attack planeswalkers you control unless their controller "
        "pays {1} for each creature they control that's attacking a planeswalker you control."
    }
    field: list[Json] = [{"card": "Keeper", "tapped": True}, {"card": "Keeper"}]
    assert attack_costs(oracle, field, planeswalker=False) == 0
    assert attack_costs(oracle, field, planeswalker=True) == 2


def test_a_cost_for_basic_land_types_is_not_asked_without_a_basic_land() -> None:
    oracle = {
        "Restraint": "Domain — Creatures can't attack you unless their controller pays {X} for "
        "each creature they control that's attacking you, where X is the number of basic land "
        "types among lands you control."
    }
    field: list[Json] = [{"card": "Restraint"}, {"card": "Bear"}]
    assert attack_costs(oracle, field, planeswalker=False) == 0
    field.append({"card": "Island"})
    assert attack_costs(oracle, field, planeswalker=False) == 1


def test_a_tapped_angel_costs_nothing() -> None:
    field: list[Json] = [
        {"card": "Angel", "tapped": True},
        {"card": "Tax", "tapped": True},
    ]
    assert attack_costs(ORACLE, field, planeswalker=False) == 1


def test_each_attacking_angel_makes_a_block_cost() -> None:
    assert block_costs(ORACLE, ["Angel", "Bear", "Angel", "Tax"]) == 2


SERPENT: dict[str, str] = {
    "Serpent": "This creature can't attack unless you return an enchantment you control to its "
    "owner's hand. (This cost is paid as attackers are declared.)",
    "Tax": ORACLE["Tax"],
}


def test_only_a_cost_of_the_attackers_own_is_returned_for() -> None:
    assert returns_to_attack(SERPENT, "Serpent")
    assert not returns_to_attack(SERPENT, "Tax")


def test_each_permanent_returned_answers_one_attacker() -> None:
    asked: Json = {"action": "Answer", "pick": {"pick": "Card", "card": "Anthem"}}
    unasked: Json = {"purpose": RETURN_COST, "pick": {"pick": "Card", "card": "Tax"}}
    actions: list[Json] = [{"action": "Answer"}, asked, {"action": "Assert"}]
    questions: list[tuple[int, str, str | None, list[Json]]] = [
        (1, "DeclareAttackers", "attack", []),
        (1, "DeclareAttackers", RETURN_COST, []),
        (1, "DeclareAttackers", None, [unasked]),
    ]
    taken: set[int] = set()
    assert next_paid(actions, questions, taken) is asked
    assert next_paid(actions, questions, taken) is unasked
    assert next_paid(actions, questions, taken) is None


def test_an_aura_costs_only_the_creature_it_enchants() -> None:
    oracle = {
        "Rays": "Enchanted creature can't attack or block unless its controller pays {3}."
    }

    def target(card: str) -> Json:
        return {
            "action": "Answer",
            "kind": "Target",
            "pick": {"pick": "Card", "card": card},
        }

    rays: Json = {"action": "Cast", "card": "Rays"}
    resolve: Json = {"action": "Resolve"}
    # The first target is answered, and the second is the only one, which Vellum chooses.
    actions = [rays, target("Bear"), resolve, rays, resolve]
    forced: list[list[Json]] = [[], [], [], [], [target("Bear")], []]
    assert attached_combat_costs(oracle, actions, forced, "Bear") == 2
    assert attached_combat_costs(oracle, actions, forced, "Lion") == 0


def test_a_creature_can_owe_mana_of_its_own_to_attack_or_block() -> None:
    oracle = {"Ogre": "This creature can't attack or block unless you pay {2}."}
    assert own_combat_costs(oracle, "Ogre") == 1
    assert own_combat_costs(ORACLE, "Angel") == 0


def test_a_granted_cost_is_owed_only_on_the_turn_it_was_given() -> None:
    oracle = {
        "Entangler": "{1}{W}: Until end of turn, target creature gains \"This creature can't "
        'attack or block unless its controller pays {1} for each Cleric on the battlefield."'
    }
    give: Json = {"action": "Activate", "card": "Entangler"}
    target: Json = {
        "action": "Answer",
        "kind": "Target",
        "pick": {"pick": "Card", "card": "Bear"},
    }
    actions = [give, target, give, target]
    forced: list[list[Json]] = [[], [], [], []]
    turns = [3, 3, 3, 3]
    assert granted_combat_costs(oracle, actions, forced, turns, 3, "Bear") == 2
    assert granted_combat_costs(oracle, actions, forced, turns, 4, "Bear") == 0
    assert granted_combat_costs(oracle, actions, forced, turns, 3, "Lion") == 0


def test_a_lasting_cost_is_owed_for_a_round_after_the_ability_that_made_it() -> None:
    oracle: dict[str, str] = {
        "Sivitri": "+1: Until your next turn, creatures can't attack you or planeswalkers you "
        "control unless their controller pays 2 life for each of those creatures.\n"
        "−3: Search your library for a Dragon card.",
        "Spirit": "When this creature enters, until your next turn, creatures can't attack you "
        "unless their controller pays {2} for each of those creatures.",
    }
    field: list[Json] = [{"card": "Sivitri"}, {"card": "Spirit"}]
    assert attack_costs(oracle, field, planeswalker=False) == 0
    actions: list[Json] = [
        {"action": "Activate", "player": 0, "card": "Sivitri", "ability": {"Own": 0}},
        {"action": "Activate", "player": 0, "card": "Sivitri", "ability": {"Own": 1}},
        {"action": "Cast", "player": 0, "card": "Spirit"},
    ]
    turns: list[int] = [1, 1, 1]

    def owed(turn: int, seat: int, seats: int = 2, walker: bool = False) -> int:
        return lasting_attack_costs(oracle, actions, turns, seats, turn, seat, walker)

    assert owed(2, 0) == 2
    assert owed(2, 0, walker=True) == 1
    assert owed(2, 1) == 0
    assert owed(3, 0) == 0
    assert owed(3, 0, seats=3) == 2


def test_a_cost_for_counters_is_asked_of_an_attacker_with_counters() -> None:
    oracle = {
        "Nils": "Each creature with one or more counters on it can't attack you or planeswalkers "
        "you control unless its controller pays {X}, where X is the number of counters on that "
        "creature."
    }
    field: list[Json] = [{"card": "Nils"}]
    assert attack_costs(oracle, field, planeswalker=False) == 0
    assert attack_costs(oracle, field, planeswalker=False, counters=True) == 1
    assert attack_costs(oracle, field, planeswalker=True, counters=True) == 1
    players: list[Json] = [
        {"battlefield": [{"card": "Nils", "counters": None}]},
        {
            "battlefield": [
                {"card": "Bear", "counters": {"kind": "PlusOne", "count": 2}}
            ]
        },
    ]
    assert starts_with_counters(players, 0, "Bear")
    assert not starts_with_counters(players, 0, "Elk")


def test_an_aura_can_tax_attacking_alone() -> None:
    oracle = {
        "Wash": "Enchant creature\nEnchanted creature can't attack unless its controller pays {3}.",
        "Rays": "Enchanted creature can't attack or block unless its controller pays {3}.",
    }
    for aura, both, alone in [("Wash", 0, 1), ("Rays", 1, 0)]:
        actions: list[Json] = [{"action": "Cast", "card": aura}]
        target: Json = {"kind": "Target", "pick": {"card": "Bear"}}
        forced: list[list[Json]] = [[], [target]]
        assert attached_combat_costs(oracle, actions, forced, "Bear") == both
        assert (
            attached_combat_costs(oracle, actions, forced, "Bear", ATTACK_COST_ON)
            == alone
        )


def test_blocking_costs_for_each_such_permanent_of_an_opponent() -> None:
    oracle = {
        "Wave": "Nonblue creatures can't block creatures you control unless their controller pays 1 "
        "life for each blocking creature they control.",
    }
    wave: Json = {"card": "Wave"}
    players: list[Json] = [{"battlefield": [wave]}, {"battlefield": [wave, wave]}]
    actions: list[Json] = [{"action": "Cast", "player": 0, "card": "Wave"}]
    assert costs_against(oracle, players, actions, 1) == 2
    assert costs_against(oracle, players, actions, 0) == 2
    assert costs_against(oracle, players, [], 1) == 1


def test_a_block_cost_of_an_activated_x_lasts_for_the_turn_and_asks_nothing_for_0() -> (
    None
):
    said = {
        "War Cadence": "{X}{R}: This turn, creatures can't block unless their controller "
        "pays {X} for each blocking creature they control."
    }

    def activated(x: int) -> list[Json]:
        return [
            {"action": "Activate", "player": 0, "card": "War Cadence"},
            {"action": "Answer", "kind": "X", "pick": {"pick": "Number", "n": x}},
        ]

    actions = [*activated(1), *activated(0), *activated(2), *activated(1)]
    turns = [1, 1, 2, 2, 2, 2, 2, 2]
    assert block_costs_this_turn(said, actions, turns, 2) == 2
    assert block_costs_this_turn(said, actions, turns, 1) == 1
    assert block_costs_this_turn({}, actions, turns, 2) == 0
