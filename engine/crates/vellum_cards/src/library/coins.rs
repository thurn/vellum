//! Flipping a coin ([CR 705](https://yawgatog.com/resources/magic-rules/#R705)) and rolling a
//! die ([CR 706](https://yawgatog.com/resources/magic-rules/#R706)).

use vellum_card::CounterKind;
use vellum_engine::TurnStep;
use vellum_engine::Zone;
use vellum_scenario::prelude::{DecisionKind, Pick};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::POD;
use crate::{names, props, tokens};

/// A flip won ([CR 705.2](https://yawgatog.com/resources/magic-rules/#R7052)): "If the call
/// matches the result, the player wins the flip." What the effect does on a loss does not
/// happen, to either player. The seed is one whose first flip is won.
pub const SCENARIOS: &[Scenario] = &[Scenario::new("A flip won does nothing a loss would")
    .seed(WON_SEED)
    .at(1, P0, TurnStep::PostcombatMain)
    .permanents(P1, &[Permanent::new(names::MANA_CRYPT)])
    .library(P0, &[names::ISLAND])
    .library(P1, &[names::ISLAND, names::ISLAND])
    .actions(&[
        Action::AdvanceTo {
            turn: 2,
            step: TurnStep::Upkeep,
        },
        Action::pass(P1),
        Action::assert(Assertion::Life {
            player: P1,
            life: 20,
        }),
        Action::assert(Assertion::Life {
            player: P0,
            life: 20,
        }),
    ])];

const WON_SEED: u64 = 0;

/// A results table ([CR 706.3a]): "use the result to determine which effect listed on the
/// results table happens". Arcane Investigator rolls a d20 twice: 4 draws a card, and 15 looks
/// at the top three cards, puts one into the hand and the other two on the bottom.
///
/// [CR 706.3a]: https://yawgatog.com/resources/magic-rules/#R7063a
pub const ROLL_D20_TABLE: &[Scenario] = &[Scenario::new("A d20 runs the row its result falls in")
    .rolls(&[4, 15])
    .battlefield(
        P0,
        &[
            names::ARCANE_INVESTIGATOR,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
            names::ISLAND,
        ],
    )
    .library(
        P0,
        &[
            names::PLAINS,
            names::SWAMP,
            names::MOUNTAIN,
            names::FOREST,
            names::ISLAND,
        ],
    )
    .actions(&[
        ME.activates(names::ARCANE_INVESTIGATOR, 0),
        Action::Resolve,
        ME.has(Zone::Hand, names::PLAINS, 1),
        ME.activates(names::ARCANE_INVESTIGATOR, 0),
        Action::Resolve,
        ME.picks(names::MOUNTAIN),
        // The other two go to the bottom in an order of the player's choosing.
        ME.picks(names::SWAMP),
        ME.has(Zone::Hand, names::MOUNTAIN, 1),
        ME.has_cards(Zone::Hand, 2),
    ])];

const TRAP: &str = names::SPIKED_PIT_TRAP;

const TARGET_BEFORE_ROLL: &[Scenario] = &[
    // The first Trap loses its target. Only the second ability resolves, so it uses
    // the first roll and creates a Treasure.
    Scenario::new("Spiked Pit Trap chooses its target before it rolls")
        .rolls(&[10, 9])
        .battlefield(P0, &[TRAP, TRAP, props::VANILLA.card])
        .permanents(P0, &[Permanent::new(names::ISLAND); 10])
        .battlefield(
            P1,
            &[
                props::FLIER.card,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P1, &[props::REMOVAL.card])
        .actions(&[
            ME.activates(TRAP, 0),
            ME.targets(props::VANILLA.card),
            ME.passes(),
            THEM.casts(props::REMOVAL.card),
            THEM.targets(props::VANILLA.card),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, props::VANILLA.card, 1),
            ME.controls(tokens::TREASURE_TOKEN, 0),
            ME.activates(TRAP, 0),
            Resolve,
            THEM.has(Zone::Graveyard, props::FLIER.card, 1),
            ME.controls(tokens::TREASURE_TOKEN, 1),
        ]),
];

/// A roll with advantage ([CR 706.6]): "If a player is instructed to ignore a roll, that roll is
/// considered to have never happened. No abilities trigger because of the ignored roll". Pixie
/// Guide has Arcane Investigator roll 4 and 15. Only the 15 counts, so it looks at three cards,
/// and Brazen Dwarf triggers once.
///
/// [CR 706.6]: https://yawgatog.com/resources/magic-rules/#R7066
const ADVANTAGE: &[Scenario] = &[Scenario::new("An ignored die triggers nothing")
    .interaction(&[names::ARCANE_INVESTIGATOR, names::BRAZEN_DWARF])
    .rolls(&[4, 15])
    .battlefield(
        P0,
        &[
            names::PIXIE_GUIDE,
            names::BRAZEN_DWARF,
            names::ARCANE_INVESTIGATOR,
        ],
    )
    .permanents(P0, &[Permanent::new(names::ISLAND); 6])
    .library(
        P0,
        &[names::PLAINS, names::SWAMP, names::MOUNTAIN, names::FOREST],
    )
    .actions(&[
        ME.activates(names::ARCANE_INVESTIGATOR, 0),
        Resolve,
        ME.picks(names::MOUNTAIN),
        ME.picks(names::SWAMP),
        ME.has(Zone::Hand, names::MOUNTAIN, 1),
        stack(1),
        Resolve,
        THEM.life(19),
    ])];

const TWINS: &str = names::TWO_HEADED_GIANT;
const LUCK: &str = names::CHANCE_ENCOUNTER;

/// Two-Headed Giant attacks past `blockers` with Chance Encounter watching, on a seed whose two
/// coins come up as the test says. Flips with no winner give it no luck counter (see CR 705.2).
const fn giant_attacks(name: &'static str, seed: u64, then: &'static [Action]) -> Scenario {
    Scenario::new(name)
        .seed(seed)
        .interaction(&[LUCK])
        .battlefield(P0, &[TWINS, LUCK])
        .battlefield(P1, &[props::VANILLA.card])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(then)
}

/// "Flip two coins. If both coins come up heads, ... If both coins come up tails, ...": one
/// scenario for each way they can fall.
pub const TWO_COINS: &[Scenario] = &[
    giant_attacks(
        "Two heads give double strike and no coin flip is won",
        HEADS_HEADS,
        &[
            ME.attacks_with(TWINS),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(12),
            ME.counters(LUCK, CounterKind::Luck, 0),
        ],
    ),
    giant_attacks(
        "Two tails give menace, so one creature cannot block",
        TAILS_TAILS,
        &[
            ME.attacks_with(TWINS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.counters(LUCK, CounterKind::Luck, 0),
        ],
    ),
    giant_attacks(
        "Heads then tails give neither",
        HEADS_TAILS,
        &[
            ME.attacks_with(TWINS),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.counters(LUCK, CounterKind::Luck, 0),
        ],
    ),
    giant_attacks(
        "Tails then heads give neither",
        TAILS_HEADS,
        &[
            ME.attacks_with(TWINS),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.counters(LUCK, CounterKind::Luck, 0),
        ],
    ),
];

const HEADS_HEADS: u64 = 1;
const TAILS_TAILS: u64 = 2;
const HEADS_TAILS: u64 = 0;
const TAILS_HEADS: u64 = 4;

const RAL: &str = names::RAL_ZAREK_GUEST_LECTURER;
const WARP: &str = names::TIME_WARP;
/// Those of [`POD`].
const COMMANDERS: &[&str] = &[
    names::ADELINE_RESPLENDENT_CATHAR,
    names::URZA_LORD_HIGH_ARTIFICER,
    names::REKI_THE_HISTORY_OF_KAMIGAWA,
];
const NO_HEADS: u64 = 17;
const TWO_HEADS: u64 = 7;
const FIVE_HEADS: u64 = 19;
const MAIN: TurnStep = TurnStep::PrecombatMain;
const RAL_AT_SEVEN: &[Permanent] = &[Permanent::new(RAL).counters(CounterKind::Loyalty, 7)];

/// Ral spends his last loyalty to have P2, the last player of three to have a turn, skip turns.
const fn turns_skipped(name: &'static str, seed: u64, then: &'static [Action]) -> Scenario {
    POD.titled(name)
        .interaction(COMMANDERS)
        .seed(seed)
        .permanents(P0, RAL_AT_SEVEN)
        .library(P0, &[names::SWAMP; 8])
        .library(P1, &[names::ISLAND; 8])
        .library(P2, &[names::FOREST; 8])
        .actions(then)
}

/// "Flip five coins. Target opponent skips their next X turns, where X is the number of coins that
/// came up heads" ([CR 614.10a]): "If two effects each cause a player to skip their next occurrence,
/// that player must skip the next two". Who has drawn a card tells whose turns were taken.
///
/// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
pub const TURNS_FOR_HEADS: &[Scenario] = &[
    turns_skipped(
        "Five tails skip no turn",
        NO_HEADS,
        &[
            ME.activates(RAL, 3),
            ME.targets_player(Player(P2)),
            Resolve,
            ME.controls(RAL, 0),
            advance_to(3, MAIN),
            ME.has_cards(Zone::Hand, 0),
            Player(P1).has_cards(Zone::Hand, 1),
            Player(P2).has_cards(Zone::Hand, 1),
        ],
    ),
    turns_skipped(
        "Two heads skip two turns of the target alone",
        TWO_HEADS,
        &[
            ME.activates(RAL, 3),
            ME.targets_player(Player(P2)),
            Resolve,
            advance_to(6, MAIN),
            ME.has_cards(Zone::Hand, 2),
            Player(P1).has_cards(Zone::Hand, 3),
            Player(P2).has_cards(Zone::Hand, 0),
            advance_to(7, MAIN),
            Player(P1).has_cards(Zone::Hand, 3),
            Player(P2).has_cards(Zone::Hand, 1),
        ],
    ),
    turns_skipped(
        "Five heads skip five turns, and the sixth is taken",
        FIVE_HEADS,
        &[
            ME.activates(RAL, 3),
            ME.targets_player(Player(P2)),
            Resolve,
            advance_to(12, MAIN),
            ME.has_cards(Zone::Hand, 5),
            Player(P1).has_cards(Zone::Hand, 6),
            Player(P2).has_cards(Zone::Hand, 0),
            advance_to(13, MAIN),
            Player(P1).has_cards(Zone::Hand, 6),
            Player(P2).has_cards(Zone::Hand, 1),
        ],
    ),
    Scenario::new("An extra turn is one of the turns skipped")
        .seed(TWO_HEADS)
        .interaction(&[WARP])
        .battlefield(P0, &[names::ISLAND; 5])
        .permanents(P0, RAL_AT_SEVEN)
        .hand(P0, &[WARP])
        .library(P0, &[names::SWAMP; 3])
        .library(P1, &[names::ISLAND; 3])
        .actions(&[
            ME.casts(WARP),
            ME.targets_player(THEM),
            Resolve,
            ME.activates(RAL, 3),
            Resolve,
            advance_to(2, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 0),
            advance_to(3, MAIN),
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 1),
        ]),
];

/// "Any number of target players each discard a card", of three players, one of them left out.
const DISCARDS_OF_SOME: &[Scenario] = &[POD
    .titled("Only the players targeted discard")
    .interaction(COMMANDERS)
    .permanents(P0, &[Permanent::new(RAL).counters(CounterKind::Loyalty, 3)])
    .hand(P0, &[names::SWAMP])
    .hand(P1, &[names::ISLAND])
    .hand(P2, &[names::FOREST])
    .actions(&[
        ME.activates(RAL, 1),
        ME.target_count(2),
        ME.targets_player(ME),
        ME.targets_player(Player(P2)),
        Resolve,
        ME.has(Zone::Graveyard, names::SWAMP, 1),
        Player(P1).has_cards(Zone::Hand, 1),
        Player(P2).has(Zone::Graveyard, names::FOREST, 1),
        ME.has_loyalty(RAL, 2),
    ])];

const COMMANDERS_AND_BOLT: &[&str] = &[
    names::ADELINE_RESPLENDENT_CATHAR,
    names::URZA_LORD_HIGH_ARTIFICER,
    names::REKI_THE_HISTORY_OF_KAMIGAWA,
    names::LIGHTNING_BOLT,
];
const VORTEX: &str = names::MUTALITH_VORTEX_BEAST;

/// "Flip a coin for each opponent you have", with two of them: the first flip, for the next player,
/// is won and the second is lost, so one card is drawn and only the second opponent is damaged.
const VORTEX_OF_THREE: &[Scenario] = &[
    POD.titled("Each flip is paired with its opponent")
        .seed(HEADS_TAILS)
        .interaction(COMMANDERS)
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[VORTEX])
        .library(P0, &[names::SWAMP])
        .actions(&[
            ME.casts(VORTEX),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, names::SWAMP, 1),
            ME.life(40),
            Player(P1).life(40),
            Player(P2).life(37),
        ]),
    POD.titled("An opponent who left before the trigger resolves gets no coin")
        .seed(HEADS_TAILS)
        .interaction(COMMANDERS_AND_BOLT)
        .life(P1, 3)
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[VORTEX, names::LIGHTNING_BOLT])
        .library(P0, &[names::SWAMP])
        .actions(&[
            ME.casts(VORTEX),
            Resolve,
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, names::SWAMP, 1),
            Player(P2).life(40),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::MANA_CRYPT, SCENARIOS),
    (names::ARCANE_INVESTIGATOR, ROLL_D20_TABLE),
    (TRAP, TARGET_BEFORE_ROLL),
    (names::PIXIE_GUIDE, ADVANTAGE),
    (TWINS, TWO_COINS),
    (RAL, TURNS_FOR_HEADS),
    (RAL, DISCARDS_OF_SOME),
    (VORTEX, VORTEX_OF_THREE),
];
