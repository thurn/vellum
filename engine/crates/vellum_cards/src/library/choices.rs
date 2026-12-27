//! Choices made while a spell or ability resolves
//! ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)).

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::prelude::{Player, advance_to};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{Counters, ME, Player, Resolve, THEM, advance_to};

use crate::{names, props};

const SPELLBINDER: &str = names::ELITE_SPELLBINDER;

/// A player who may choose a card may choose none, and then nothing is done to any
/// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an effect of a
/// spell or ability offers any choices other than choices already made as part of casting
/// the spell, activating the ability, or otherwise putting the spell or ability on the
/// stack, the player announces these while applying the effect."
pub const SCENARIOS: &[Scenario] = &[Scenario::new("A player who may choose a card chooses none")
    .hand(P0, &[SPELLBINDER])
    .permanents(P0, &[Permanent::new(names::PLAINS); 3])
    .library(P0, &[names::PLAINS])
    .hand(P1, &[props::ARTIFACT.card, names::ISLAND])
    .library(P1, &[names::ISLAND])
    .actions(&[
        Action::cast(P0, SPELLBINDER),
        Action::Resolve,
        Action::Resolve,
        Action::answer(P0, DecisionKind::YesNo, Pick::No),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Hand,
            card: Some(props::ARTIFACT.card),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P1,
            zone: Zone::Exile,
            card: None,
            count: 0,
        }),
    ])];

/// A player may pay any amount of their energy as an effect resolves, from none to all of it
/// ([CR 107.1c](https://yawgatog.com/resources/magic-rules/#R1071c)): "If a rule or ability
/// instructs a player to choose “any number,” that player may choose any positive number or
/// zero." What follows reads the amount paid: Wrath of the Skies with X = 3 and 2 of the 3
/// energy paid destroys the mana value 0 and 2 permanents and keeps the mana value 3 one.
pub const PAY_ANY_COUNTERS: &[Scenario] = &[
    Scenario::new("Wrath of the Skies pays part of its energy and sweeps up to that mana value")
        .hand(P0, &[names::WRATH_OF_THE_SKIES])
        .permanents(P0, &[Permanent::new(names::PLAINS); 5])
        .battlefield(
            P1,
            &[names::ORNITHOPTER, names::GRIZZLY_BEARS, names::HIRED_BLADE],
        )
        .actions(&[
            ME.casts(names::WRATH_OF_THE_SKIES),
            ME.answers(DecisionKind::X, Pick::Number { n: 3 }),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.player_counters(CounterKind::Energy, 1),
            THEM.controls(names::ORNITHOPTER, 0),
            THEM.controls(names::GRIZZLY_BEARS, 0),
            THEM.controls(names::HIRED_BLADE, 1),
        ]),
    Scenario::new("Wrath of the Skies can pay 33 of 129 energy")
        .hand(P0, &[names::WRATH_OF_THE_SKIES])
        .permanents(P0, &[Permanent::new(names::PLAINS); 3])
        .player_counters(
            P0,
            &[Counters {
                kind: CounterKind::Energy,
                count: 128,
            }],
        )
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .actions(&[
            ME.casts(names::WRATH_OF_THE_SKIES),
            ME.answers(DecisionKind::X, Pick::Number { n: 1 }),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 33 }),
            ME.player_counters(CounterKind::Energy, 96),
            THEM.controls(names::GRIZZLY_BEARS, 0),
        ]),
];

/// A spell that says "Choose one or both —" may follow both of its modes
/// ([CR 700.2](https://yawgatog.com/resources/magic-rules/#R7002)): "A spell or ability is
/// modal if it has two or more options in a bulleted list preceded by instructions for a
/// player to choose a number of those options, such as “Choose one —.”" Overwhelming Surge
/// with both modes deals 3 damage to a 3/3 and destroys a noncreature artifact.
pub const MODE_RANGE: &[Scenario] =
    &[
        Scenario::new("Overwhelming Surge with both modes kills a 3/3 and destroys an artifact")
            .hand(P0, &[names::OVERWHELMING_SURGE])
            .permanents(P0, &[Permanent::new(names::MOUNTAIN); 3])
            .battlefield(
                P1,
                &[props::ARTIFACT.card, props::GREEN_WHITE_CREATURE.card],
            )
            .actions(&[
                ME.casts(names::OVERWHELMING_SURGE),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                Resolve,
                THEM.controls(props::GREEN_WHITE_CREATURE.card, 0),
                THEM.controls(props::ARTIFACT.card, 0),
            ]),
    ];

/// A spell's "another target" can't choose what its earlier target chose (see
/// [CR 115.3](https://yawgatog.com/resources/magic-rules/#R1153)): "If the spell or ability
/// uses the word "target" in multiple places, the same object or player can be chosen once for
/// each instance of the word "target" (as long as it fits the targeting criteria)." Bond of
/// Passion takes the opponent's only creature, so its 2 damage goes to a player: the damage
/// target offers the two players and no creature.
pub const DISTINCT_TARGETS: &[Scenario] =
    &[
        Scenario::new("Bond of Passion's damage can't go to the creature it takes")
            .hand(P0, &[names::BOND_OF_PASSION])
            .permanents(P0, &[Permanent::new(names::MOUNTAIN); 6])
            .battlefield(P1, &[props::VANILLA.card])
            .library(P0, &[names::MOUNTAIN])
            .library(P1, &[names::MOUNTAIN])
            .actions(&[
                ME.casts(names::BOND_OF_PASSION),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets_player(THEM),
                Resolve,
                ME.controls(props::VANILLA.card, 1),
                THEM.life(18),
                ME.life(20),
            ]),
    ];

/// The Legend of Yangchen resolves its first chapter against an opponent with two permanents to
/// choose from and a creature whose mana value is too low.
const fn yangchen(title: &'static str) -> Scenario {
    Scenario::new(title)
        .interaction(&[names::SERRA_ANGEL, names::AIR_ELEMENTAL])
        .battlefield(P0, &[names::PLAINS; 5])
        .hand(P0, &[names::THE_LEGEND_OF_YANGCHEN])
        .battlefield(
            P1,
            &[
                names::SERRA_ANGEL,
                names::AIR_ELEMENTAL,
                names::GRIZZLY_BEARS,
            ],
        )
}

/// "Starting with you, each player chooses up to one permanent ... Exile those permanents": the
/// controller chooses first even on another player's turn, a choice the card puts in place of
/// the usual order ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)): "the active
/// player (the player whose turn it is) makes any choices required, then the next player in turn
/// order". "Then the actions happen simultaneously." Two players may choose the same permanent.
pub const STARTING_WITH_YOU: &[Scenario] = &[
    yangchen("Each player's chosen permanent is exiled").actions(&[
        ME.casts(names::THE_LEGEND_OF_YANGCHEN),
        Resolve,
        Resolve,
        ME.yes(),
        ME.picks(names::SERRA_ANGEL),
        THEM.yes(),
        THEM.picks(names::AIR_ELEMENTAL),
        THEM.has(Zone::Exile, names::SERRA_ANGEL, 1),
        THEM.has(Zone::Exile, names::AIR_ELEMENTAL, 1),
        THEM.controls(names::GRIZZLY_BEARS, 1),
    ]),
    yangchen("Both players choose the same permanent").actions(&[
        ME.casts(names::THE_LEGEND_OF_YANGCHEN),
        Resolve,
        Resolve,
        ME.yes(),
        ME.picks(names::SERRA_ANGEL),
        THEM.yes(),
        THEM.picks(names::SERRA_ANGEL),
        THEM.has(Zone::Exile, names::SERRA_ANGEL, 1),
        THEM.controls(names::AIR_ELEMENTAL, 1),
    ]),
    yangchen("The Saga's controller chooses first on the opponent's turn")
        .interaction(&[
            names::SERRA_ANGEL,
            names::AIR_ELEMENTAL,
            names::VEDALKEN_ORRERY,
        ])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                names::VEDALKEN_ORRERY,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(names::THE_LEGEND_OF_YANGCHEN),
            Resolve,
            Resolve,
            ME.yes(),
            ME.picks(names::SERRA_ANGEL),
            THEM.no(),
            THEM.has(Zone::Exile, names::SERRA_ANGEL, 1),
            THEM.controls(names::AIR_ELEMENTAL, 1),
        ]),
];

/// A privately chosen card in hand whose mana value the damaged player guesses without seeing
/// it ([CR 608.2d], [CR 202.3d], [CR 202.3e], [CR 709.4b]): X is 0 in hand, a split card has
/// the combined mana value of both halves, a land cannot be cast even on a wrong guess, an empty
/// hand asks nothing, and in a three-player game only the damaged player guesses.
///
/// [CR 202.3d]: https://yawgatog.com/resources/magic-rules/#R2023d
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
/// [CR 709.4b]: https://yawgatog.com/resources/magic-rules/#R7094b
pub const GUESS_CHOSEN_MANA_VALUE: &[Scenario] = &[
    Scenario::new("Master of Predicaments with an empty hand asks no guess")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[names::MASTER_OF_PREDICAMENTS])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.attacks_with(names::MASTER_OF_PREDICAMENTS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("Master of Predicaments cannot play a chosen land even on a wrong guess")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[names::MASTER_OF_PREDICAMENTS])
        .hand(P0, &[names::ISLAND, names::SERRA_ANGEL])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.attacks_with(names::MASTER_OF_PREDICAMENTS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.picks(names::ISLAND),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.controls(names::ISLAND, 0),
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Master of Predicaments may decline the free cast on a wrong guess")
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[names::MASTER_OF_PREDICAMENTS])
        .hand(P0, &[names::SERRA_ANGEL, names::ISLAND])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.attacks_with(names::MASTER_OF_PREDICAMENTS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.picks(names::SERRA_ANGEL),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.controls(names::SERRA_ANGEL, 0),
            ME.has(Zone::Hand, names::SERRA_ANGEL, 1),
        ]),
    Scenario::new("Master of Predicaments treats X as zero in hand")
        .interaction(&[names::HURRICANE])
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[names::MASTER_OF_PREDICAMENTS])
        .hand(P0, &[names::HURRICANE, names::ISLAND])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.attacks_with(names::MASTER_OF_PREDICAMENTS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.picks(names::HURRICANE),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.chooses(DecisionKind::CastOffer, names::HURRICANE),
            Resolve,
            ME.has(Zone::Graveyard, names::HURRICANE, 1),
            ME.life(20),
        ]),
    Scenario::new("Master of Predicaments uses a split card's combined mana value")
        .interaction(&[names::ALIVE_WELL])
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[names::MASTER_OF_PREDICAMENTS])
        .hand(P0, &[names::ALIVE_WELL, names::ISLAND])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .actions(&[
            ME.attacks_with(names::MASTER_OF_PREDICAMENTS),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.picks(names::ALIVE_WELL),
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            ME.chooses(DecisionKind::CastOffer, names::ALIVE_WELL),
            Resolve,
            ME.controls("Centaur Token", 1),
            ME.has(Zone::Graveyard, names::ALIVE_WELL, 1),
        ]),
    Scenario::new("Master of Predicaments asks only the damaged player in a three-player game")
        .seats(3)
        .at(1, P0, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[names::MASTER_OF_PREDICAMENTS])
        .hand(P0, &[names::SERRA_ANGEL, names::ISLAND])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .library(P2, &[names::ISLAND])
        .actions(&[
            Player(P0).attacks_with(names::MASTER_OF_PREDICAMENTS),
            Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            Player(P0).picks(names::SERRA_ANGEL),
            Player(P1).answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Player(P0).chooses(DecisionKind::CastOffer, names::SERRA_ANGEL),
            Resolve,
            Player(P0).controls(names::SERRA_ANGEL, 1),
            Player(P1).life(16),
            Player(P2).life(20),
        ]),
];

const TORMENTOR: &str = names::INDULGENT_TORMENTOR;
const BEARS: &str = names::GRIZZLY_BEARS;

/// Player 0's next upkeep, with Indulgent Tormentor out. The turn's draw follows the upkeep, so
/// one Plains in hand is that draw and two say the Tormentor drew one as well.
const fn tormented(title: &'static str) -> Scenario {
    Scenario::new(title)
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[TORMENTOR])
        .library(P0, &[names::PLAINS; 3])
}

/// "Draw a card unless target opponent sacrifices a creature of their choice or pays 3 life":
/// the opponent is asked which, or to decline, and only about what they can pay (see
/// [CR 118.3](https://yawgatog.com/resources/magic-rules/#R1183)): "A player can't pay a cost
/// without having the necessary resources to pay it fully."
pub const SACRIFICE_OR_LIFE: &[Scenario] = &[
    tormented("The opponent is asked to sacrifice, pay 3 life or decline")
        .battlefield(P1, &[BEARS])
        .actions(&[advance_to(3, TurnStep::Upkeep), Resolve, THEM.life(20)]),
    tormented("The opponent sacrifices a creature and no card is drawn")
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    tormented("The opponent pays 3 life and keeps their creature")
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            THEM.controls(BEARS, 1),
            THEM.life(17),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    tormented("The opponent declines and the card is drawn")
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.answers(DecisionKind::Mode, Pick::Done),
            THEM.controls(BEARS, 1),
            THEM.life(20),
            ME.has(Zone::Hand, names::PLAINS, 2),
        ]),
    tormented("An opponent with 2 life and no creature is not asked, and the card is drawn")
        .life(P1, 2)
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.life(2),
            advance_to(3, TurnStep::PrecombatMain),
            ME.has(Zone::Hand, names::PLAINS, 2),
        ]),
    tormented("An opponent at exactly 3 life may pay it")
        .life(P1, 3)
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            THEM.life(0),
            ME.has(Zone::Hand, names::PLAINS, 0),
        ]),
    tormented("Only the targeted opponent of two is asked, and pays with their own creature")
        .seats(3)
        .at(3, P2, TurnStep::End)
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            Player(P2).has(Zone::Graveyard, BEARS, 1),
            THEM.controls(BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("A borrowed creature sacrificed to Indulgent Tormentor goes to its owner")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[names::CONTROL_MAGIC])
        .battlefield(P0, &[TORMENTOR, BEARS])
        .library(P0, &[names::PLAINS; 3])
        .hand(P1, &[names::CONTROL_MAGIC])
        .battlefield(P1, &[names::ISLAND; 4])
        .actions(&[
            THEM.casts(names::CONTROL_MAGIC),
            THEM.targets(BEARS),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            THEM.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
];

const KURKESH: &str = names::KURKESH_ONAKKE_ANCIENT;
const AEOLIPILE: &str = names::AEOLIPILE;
const ROD: &str = names::ROD_OF_RUIN;

/// Player 0 with Kurkesh and a Mountain for its {R}, and `lands` more for the activation.
const fn onakke(title: &'static str) -> Scenario {
    Scenario::new(title).library(P0, &[names::PLAINS; 3])
}

/// "Whenever you activate an ability of an artifact, if it isn't a mana ability, you may pay
/// {R}. If you do, copy that ability." The copy may take new targets (see
/// [CR 707.10c](https://yawgatog.com/resources/magic-rules/#R70710c)): "The player may leave
/// any number of the targets unchanged".
pub const COPIED_ACTIVATIONS: &[Scenario] = &[
    onakke("Kurkesh copies the ability of an artifact sacrificed to activate it")
        .interaction(&[AEOLIPILE])
        .battlefield(P0, &[KURKESH, AEOLIPILE, names::MOUNTAIN, names::MOUNTAIN])
        .actions(&[
            ME.activates(AEOLIPILE, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.yes(),
            ME.targets_player(ME),
            Resolve,
            ME.life(18),
            Resolve,
            THEM.life(18),
        ]),
    onakke("Kurkesh's controller declines and the ability happens once")
        .interaction(&[AEOLIPILE])
        .battlefield(P0, &[KURKESH, AEOLIPILE, names::MOUNTAIN, names::MOUNTAIN])
        .actions(&[
            ME.activates(AEOLIPILE, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.no(),
            Resolve,
            THEM.life(18),
            ME.life(20),
        ]),
    onakke("Kurkesh's copy can be turned on a third player")
        .interaction(&[ROD])
        .seats(3)
        .battlefield(
            P0,
            &[
                KURKESH,
                ROD,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.activates(ROD, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.yes(),
            ME.targets_player(Player(P2)),
            Resolve,
            Resolve,
            THEM.life(19),
            Player(P2).life(19),
        ]),
    onakke("Kurkesh copies an artifact's ability that has no target")
        .interaction(&[names::JAYEMDAE_TOME])
        .battlefield(
            P0,
            &[
                KURKESH,
                names::JAYEMDAE_TOME,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.activates(names::JAYEMDAE_TOME, 0),
            Resolve,
            ME.yes(),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 2),
        ]),
    onakke("Kurkesh ignores a mana ability and a card cycled from a hand")
        .interaction(&[names::SOL_RING, names::HOLLOW_ONE])
        .battlefield(
            P0,
            &[KURKESH, names::SOL_RING, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P0, &[names::HOLLOW_ONE])
        .actions(&[
            ME.activates(names::HOLLOW_ONE, 1),
            Resolve,
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    onakke("Kurkesh copies an ability countered before its trigger resolves, as it last was")
        .interaction(&[ROD, names::STIFLE])
        .battlefield(P0, &[KURKESH, ROD, names::MOUNTAIN, names::MOUNTAIN])
        .permanents(P0, &[Permanent::new(names::MOUNTAIN); 2])
        .hand(P1, &[names::STIFLE])
        .battlefield(P1, &[names::ISLAND])
        .actions(&[
            ME.activates(ROD, 0),
            ME.targets_player(THEM),
            THEM.casts(names::STIFLE),
            THEM.chooses(DecisionKind::Target, ROD),
            Resolve,
            Resolve,
            ME.yes(),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ELITE_SPELLBINDER, SCENARIOS),
    (names::WRATH_OF_THE_SKIES, PAY_ANY_COUNTERS),
    (names::OVERWHELMING_SURGE, MODE_RANGE),
    (names::BOND_OF_PASSION, DISTINCT_TARGETS),
    (names::THE_LEGEND_OF_YANGCHEN, STARTING_WITH_YOU),
    (names::MASTER_OF_PREDICAMENTS, GUESS_CHOSEN_MANA_VALUE),
    (TORMENTOR, SACRIFICE_OR_LIFE),
    (KURKESH, COPIED_ACTIVATIONS),
];
