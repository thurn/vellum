//! Damage dealt to a permanent instead of a player ([CR 614.9]), the total damage a source deals
//! at one time, the greatest power among a player's creatures as one of them dies, exchanged
//! life totals ([CR 701.12c]), one object exiled for each point of life lost, damage from a source that has left and the cards two players each
//! reveal.
//!
//! [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
//! [CR 701.12c]: https://yawgatog.com/resources/magic-rules/#R70112c

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack, wins};

use crate::names;

const ADAMANTOISE: &str = names::ANCIENT_ADAMANTOISE;
const TREASURE: &str = "Treasure Token";
/// A 6/4 creature with no abilities.
const WURM: &str = names::CRAW_WURM;
const GREAT_POWER: &str = names::WITH_GREAT_POWER;
const SPINNERET: &str = names::SPINNERET_AND_SPIDERLING;
const KRAVEN: &str = names::KRAVEN_THE_HUNTER;
const NEGATIVE: &str = names::MISTER_NEGATIVE;
const LUCK: &str = names::PARKER_LUCK;
const MASTERY: &str = names::LICHS_MASTERY;
const GREED: &str = names::GREED;
const FLAMECALLER: &str = names::VALLEY_FLAMECALLER;
const PYROMANCER: &str = names::VIASHINO_PYROMANCER;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const GIANT: &str = names::HILL_GIANT;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;

/// "All damage that would be dealt to you is dealt to enchanted creature instead" ([CR 614.9]):
/// the creature is dealt the damage and you lose no life. Once the creature is gone the damage
/// is dealt to you.
///
/// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
const REDIRECTED: &[Scenario] = &[
    Scenario::new("Damage to you is dealt to the creature With Great Power enchants")
        .interaction(&[BOLT, ELVES])
        .battlefield(
            P0,
            &[ELVES, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[GREAT_POWER, BOLT, BOLT])
        .actions(&[
            ME.casts(GREAT_POWER),
            Resolve,
            ME.pt(ELVES, 3, 3),
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(20),
            ME.has(Zone::Graveyard, ELVES, 1),
            ME.has(Zone::Graveyard, GREAT_POWER, 1),
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(17),
        ]),
    Scenario::new("With Great Power moves combat damage to you and no damage to opponents")
        .interaction(&[BOLT])
        .battlefield(P0, &[GIANT, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .hand(P0, &[GREAT_POWER, BOLT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(GREAT_POWER),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            ME.controls(GIANT, 1),
        ]),
];

/// "Damage isn't removed from this creature during cleanup steps" ([CR 514.2]): "all damage
/// marked on permanents (including phased-out permanents) is removed". 18 damage in one turn and
/// 3 in the next are lethal to a creature of toughness 20.
///
/// [CR 514.2]: https://yawgatog.com/resources/magic-rules/#R5142
const DAMAGE_STAYS: &[Scenario] =
    &[
        Scenario::new("Ancient Adamantoise keeps its damage into the next turn and dies of more")
            .interaction(&[BOLT, WURM])
            .battlefield(P0, &[ADAMANTOISE])
            // Tapped, so that the Bolt waits for the next turn.
            .permanents(P0, &[Permanent::new(MOUNTAIN).tapped()])
            .hand(P0, &[BOLT])
            .battlefield(P1, &[WURM, WURM, WURM])
            .at(2, P1, TurnStep::PrecombatMain)
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(WURM),
                THEM.attacks_with(WURM),
                THEM.attacks_with(WURM),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                advance_to(3, TurnStep::PrecombatMain),
                ME.controls(ADAMANTOISE, 1),
                ME.casts(BOLT),
                ME.targets(ADAMANTOISE),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, ADAMANTOISE, 1),
                ME.controls(TREASURE, 10),
                ME.tapped(TREASURE, 10),
            ]),
    ];

/// "All damage that would be dealt to you and other permanents you control is dealt to this
/// creature instead" ([CR 614.9]): your creatures survive what would destroy them, and an
/// opponent's do not.
///
/// [CR 614.9]: https://yawgatog.com/resources/magic-rules/#R6149
const REDIRECTED_FROM_PERMANENTS: &[Scenario] = &[
    Scenario::new("Ancient Adamantoise is dealt the damage of your other creatures")
        .interaction(&[names::PYROCLASM])
        .battlefield(P0, &[ADAMANTOISE, BEARS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[names::PYROCLASM])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(names::PYROCLASM),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 0),
            ME.controls(ADAMANTOISE, 1),
        ]),
    Scenario::new("A creature that blocks beside Ancient Adamantoise is dealt no damage")
        .interaction(&[WURM])
        .battlefield(P0, &[ADAMANTOISE, BEARS])
        .battlefield(P1, &[WURM])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(WURM),
            ME.chooses(DecisionKind::Blocker, BEARS),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::PostcombatMain),
            ME.controls(BEARS, 1),
            ME.life(20),
        ]),
];

/// "+2/+2 for each Aura and Equipment attached to it": those attached to the enchanted creature
/// alone, With Great Power itself among them.
const ATTACHED: &[Scenario] =
    &[
        Scenario::new("With Great Power counts what is attached to the creature it enchants")
            .interaction(&[names::BONESPLITTER])
            .battlefield(
                P0,
                &[
                    BEARS,
                    names::BONESPLITTER,
                    names::BONESPLITTER,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                    PLAINS,
                ],
            )
            .hand(P0, &[GREAT_POWER])
            .actions(&[
                ME.casts(GREAT_POWER),
                Resolve,
                ME.pt(BEARS, 4, 4),
                ME.activates(names::BONESPLITTER, 1),
                Resolve,
                ME.pt(BEARS, 8, 6),
            ]),
    ];

/// "Whenever ~ deals 4 or more damage": 4 triggers it and 3 does not.
const DEALS_AT_LEAST: &[Scenario] = &[
    Scenario::new("Spinneret and Spiderling dealing 4 damage exiles a card to play")
        .permanents(
            P0,
            &[Permanent::new(SPINNERET).counters(CounterKind::PlusOne, 3)],
        )
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPINNERET),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.life(16),
            ME.has(Zone::Exile, FOREST, 1),
            advance_to(1, TurnStep::PostcombatMain),
            ME.plays(FOREST),
            ME.controls(FOREST, 1),
        ]),
    Scenario::new("Spinneret and Spiderling dealing 3 damage exiles nothing")
        .permanents(
            P0,
            &[Permanent::new(SPINNERET).counters(CounterKind::PlusOne, 2)],
        )
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPINNERET),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.has(Zone::Exile, FOREST, 0),
        ]),
    Scenario::new("Another creature dealing 4 or more damage is not Spinneret and Spiderling")
        .permanents(
            P0,
            &[
                Permanent::new(SPINNERET),
                Permanent::new(GIANT).counters(CounterKind::PlusOne, 1),
            ],
        )
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            ME.has(Zone::Exile, FOREST, 0),
        ]),
];

/// "A creature an opponent controls with the greatest power among creatures that player controls
/// dies": the greatest alone, each of several tied for it that die together, and none of yours.
/// It is read as the creatures last existed on the battlefield ([CR 603.10a]).
///
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
const GREATEST_DIES: &[Scenario] = &[
    Scenario::new("Kraven triggers as the greatest creature of an opponent dies, not a lesser one")
        .interaction(&[BOLT])
        .battlefield(P0, &[KRAVEN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[GIANT, BEARS])
        .hand(P0, &[BOLT, BOLT])
        .library(P0, &[FOREST, ISLAND, FOREST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            stack(0),
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            stack(1),
            Resolve,
            ME.counters(KRAVEN, CounterKind::PlusOne, 1),
            ME.has(Zone::Hand, FOREST, 1),
        ]),
    Scenario::new("Kraven triggers for each creature tied for the greatest power")
        .interaction(&[names::PYROCLASM])
        .battlefield(P0, &[KRAVEN, BEARS, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS, BEARS])
        .hand(P0, &[names::PYROCLASM])
        .library(P0, &[FOREST, ISLAND, FOREST])
        .actions(&[
            ME.casts(names::PYROCLASM),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            ME.counters(KRAVEN, CounterKind::PlusOne, 2),
            ME.has_cards(Zone::Hand, 2),
        ]),
];

/// The seven lands that cast Mister Negative.
const NEGATIVE_LANDS: &[&str] = &[PLAINS, PLAINS, PLAINS, PLAINS, SWAMP, SWAMP, SWAMP];
/// A library with more cards than any exchange here draws.
const LIBRARY: &[&str] = &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND];

/// "Exchange life totals with target opponent. If you lost life this way, draw that many cards"
/// ([CR 701.12c]): "each player gains or loses the amount of life necessary to equal the other
/// player's previous life total." A player who can't gain life can't become the higher ([CR
/// 119.7]).
///
/// [CR 119.7]: https://yawgatog.com/resources/magic-rules/#R1197
/// [CR 701.12c]: https://yawgatog.com/resources/magic-rules/#R70112c
const EXCHANGED: &[Scenario] = &[
    Scenario::new("Exchanging down to a lower life total draws that many cards")
        .battlefield(P0, NEGATIVE_LANDS)
        .hand(P0, &[NEGATIVE])
        .library(P0, LIBRARY)
        .life(P1, 15)
        .actions(&[
            ME.casts(NEGATIVE),
            Resolve,
            Resolve,
            ME.yes(),
            ME.life(15),
            THEM.life(20),
            ME.has_cards(Zone::Hand, 5),
        ]),
    Scenario::new("Exchanging up to a higher life total draws nothing")
        .battlefield(P0, NEGATIVE_LANDS)
        .hand(P0, &[NEGATIVE])
        .library(P0, LIBRARY)
        .life(P0, 4)
        .actions(&[
            ME.casts(NEGATIVE),
            Resolve,
            Resolve,
            ME.yes(),
            ME.life(20),
            THEM.life(4),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Declining to exchange life totals changes nothing")
        .battlefield(P0, NEGATIVE_LANDS)
        .hand(P0, &[NEGATIVE])
        .library(P0, LIBRARY)
        .life(P1, 15)
        .actions(&[
            ME.casts(NEGATIVE),
            Resolve,
            Resolve,
            ME.no(),
            ME.life(20),
            THEM.life(15),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("The life gained in an exchange triggers Ajani's Pridemate")
        .interaction(&[names::AJANIS_PRIDEMATE])
        .battlefield(P0, NEGATIVE_LANDS)
        .permanents(P0, &[Permanent::new(names::AJANIS_PRIDEMATE)])
        .hand(P0, &[NEGATIVE])
        .library(P0, LIBRARY)
        .life(P0, 10)
        .life(P1, 17)
        .actions(&[
            ME.casts(NEGATIVE),
            Resolve,
            Resolve,
            ME.yes(),
            ME.life(17),
            THEM.life(10),
            Resolve,
            ME.counters(names::AJANIS_PRIDEMATE, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("No exchange happens when the player with less life can't gain life")
        .interaction(&[names::RAMPAGING_FEROCIDON])
        .battlefield(P0, NEGATIVE_LANDS)
        .battlefield(P1, &[names::RAMPAGING_FEROCIDON])
        .hand(P0, &[NEGATIVE])
        .library(P0, LIBRARY)
        .life(P1, 15)
        .actions(&[
            ME.casts(NEGATIVE),
            Resolve,
            Resolve,
            Resolve,
            ME.life(19),
            THEM.life(15),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "They each lose life equal to the mana value of the card revealed by the other player. Then
/// they each put the card they revealed into their hand."
const REVEALED: &[Scenario] = &[
    Scenario::new("Parker Luck costs each player the mana value of the other's card")
        .interaction(&[BOLT])
        .battlefield(P0, &[LUCK])
        .library(P0, &[GIANT, ISLAND])
        .library(P1, &[BOLT, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            ME.targets_player(ME),
            Resolve,
            ME.life(19),
            THEM.life(16),
            ME.has(Zone::Hand, GIANT, 1),
            THEM.has(Zone::Hand, BOLT, 1),
        ]),
    Scenario::new("A player with no library reveals nothing to Parker Luck")
        .battlefield(P0, &[LUCK])
        .library(P0, &[GIANT, ISLAND])
        .library(P1, &[])
        .actions(&[
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            ME.targets_player(ME),
            Resolve,
            ME.life(20),
            THEM.life(16),
            ME.has(Zone::Hand, GIANT, 1),
        ]),
    Scenario::new("Parker Luck leaves out a player it doesn't target")
        .interaction(&[
            BOLT,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[LUCK])
        .library(P0, &[GIANT, ISLAND])
        .library(P1, &[BOLT, ISLAND])
        .library(P2, &[BEARS, ISLAND])
        .actions(&[
            advance_to(1, TurnStep::PostcombatMain),
            Player(P0).passes(),
            Player(P0).targets_player(Player(P0)),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            Player(P0).life(38),
            Player(P1).life(40),
            Player(P2).life(36),
            Player(P0).has(Zone::Hand, GIANT, 1),
            Player(P1).has_cards(Zone::Hand, 0),
            Player(P2).has(Zone::Hand, BEARS, 1),
        ]),
];

/// "If a Lizard ... you control would deal damage" asks who controlled a source that has left, as
/// it last existed ([CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's
/// last known information." P0 controlled P1's Viashino Pyromancer when Lightning Bolt destroyed
/// it, so its enters ability deals 3 damage.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const DEPARTED_SOURCE: &[Scenario] =
    &[
        Scenario::new("Valley Flamecaller adds to the damage of a stolen Lizard that has died")
            .interaction(&[PYROMANCER, names::REANIMATE, BOLT])
            .battlefield(P0, &[FLAMECALLER, SWAMP])
            .hand(P0, &[names::REANIMATE])
            .battlefield(P1, &[MOUNTAIN])
            .hand(P1, &[BOLT])
            .graveyard(P1, &[PYROMANCER])
            .actions(&[
                ME.casts(names::REANIMATE),
                Resolve,
                ME.targets_player(THEM),
                THEM.casts(BOLT),
                THEM.targets(PYROMANCER),
                Resolve,
                THEM.has(Zone::Graveyard, PYROMANCER, 1),
                THEM.life(17),
            ]),
    ];

/// "For each 1 life you lost, exile a permanent you control or a card from your hand or
/// graveyard" ([CR 608.2c]): "The controller of the spell or ability follows its instructions in
/// the order written." Each point is one choice among what its player has left ([CR 609.3]): "If
/// an effect attempts to do something impossible, it does only as much as possible."
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
/// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
const EXILED_FOR_LIFE: &[Scenario] = &[
    Scenario::new("Lich's Mastery exiles from the battlefield, the hand and the graveyard")
        .interaction(&[BOLT])
        .battlefield(P0, &[MASTERY, MOUNTAIN, BEARS])
        .hand(P0, &[BOLT, FOREST])
        .graveyard(P0, &[GIANT])
        .battlefield(P1, &[WURM])
        .hand(P1, &[SWAMP])
        .graveyard(P1, &[FOREST])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            ME.picks(FOREST),
            ME.picks(GIANT),
            ME.life(17),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Exile, FOREST, 1),
            ME.has(Zone::Exile, GIANT, 1),
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.controls(MASTERY, 1),
            ME.controls(MOUNTAIN, 1),
            THEM.controls(WURM, 1),
            THEM.has(Zone::Hand, SWAMP, 1),
            THEM.has(Zone::Graveyard, FOREST, 1),
        ]),
    Scenario::new("Lich's Mastery keeps a player at less than 0 life in the game")
        .interaction(&[BOLT])
        .life(P0, 2)
        .battlefield(P0, &[MASTERY])
        .graveyard(P0, &[GIANT, BEARS, WURM])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(1, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            ME.picks(GIANT),
            ME.picks(BEARS),
            ME.picks(WURM),
            ME.life(-1),
            ME.has_cards(Zone::Graveyard, 0),
            ME.controls(MASTERY, 1),
        ]),
    Scenario::new("Lich's Mastery exiles itself when nothing else is left")
        .interaction(&[BOLT])
        .battlefield(P0, &[MASTERY, BEARS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(1, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            ME.has(Zone::Exile, MASTERY, 1),
            Resolve,
            wins(THEM),
        ]),
    Scenario::new("A loss of more life than there are objects exiles them all at once")
        .battlefield(P0, &[MASTERY, SWAMP])
        .hand(P0, &[FOREST, ISLAND])
        .graveyard(P0, &[GIANT, GIANT, GIANT, BEARS, BEARS, BEARS, BEARS])
        .battlefield(P1, &[WURM, WURM])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(WURM),
            THEM.attacks_with(WURM),
            advance_to(2, TurnStep::CombatDamage),
            Resolve,
            ME.life(8),
            ME.has_cards(Zone::Exile, 11),
            ME.has_cards(Zone::Hand, 0),
            ME.has_cards(Zone::Graveyard, 0),
            Resolve,
            wins(THEM),
        ]),
    Scenario::new("Lich's Mastery may exile itself first and the rest follows")
        .interaction(&[BOLT])
        .battlefield(P0, &[MASTERY, BEARS, FOREST, GIANT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .at(1, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            ME.picks(MASTERY),
            ME.picks(BEARS),
            ME.picks(FOREST),
            ME.has(Zone::Exile, MASTERY, 1),
            ME.controls(GIANT, 1),
            stack(1),
            Resolve,
            wins(THEM),
        ]),
    Scenario::new("Life paid to Greed exiles one object for each point")
        .interaction(&[GREED])
        .battlefield(P0, &[MASTERY, GREED, SWAMP, BEARS])
        .graveyard(P0, &[GIANT])
        .library(P0, &[WURM, ISLAND])
        .actions(&[
            ME.activates(GREED, 0),
            // The life was paid as the ability was activated, so the trigger resolves first.
            Resolve,
            ME.picks(GIANT),
            ME.picks(BEARS),
            ME.life(18),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, WURM, 1),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Exile, GIANT, 1),
        ]),
    Scenario::new("Lich's Mastery exiles a stolen permanent to its owner's exile")
        .interaction(&[BOLT, names::ACT_OF_TREASON])
        .battlefield(P0, &[MASTERY, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, names::ACT_OF_TREASON])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(names::ACT_OF_TREASON),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.picks(BEARS),
            ME.picks(names::ACT_OF_TREASON),
            ME.picks(BOLT),
            THEM.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Exile, BOLT, 1),
            ME.controls(MASTERY, 1),
            ME.controls(MOUNTAIN, 4),
        ]),
];

/// "Whenever you gain life, draw that many cards" ([CR 119.9]): "If a player gains 0 life, no
/// life gain event has occurred, and these abilities won't trigger."
///
/// [CR 119.9]: https://yawgatog.com/resources/magic-rules/#R1199
const DRAWN_FOR_LIFE: &[Scenario] = &[
    Scenario::new("Lich's Mastery draws a card for each point of life gained")
        .interaction(&[names::GERRARDS_WISDOM])
        .battlefield(P0, &[MASTERY, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[names::GERRARDS_WISDOM, SWAMP])
        .library(P0, &[BEARS, FOREST, GIANT])
        .actions(&[
            ME.casts(names::GERRARDS_WISDOM),
            Resolve,
            Resolve,
            ME.life(22),
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Lich's Mastery draws nothing for a gain of 0 life")
        .interaction(&[names::GERRARDS_WISDOM])
        .battlefield(P0, &[MASTERY, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[names::GERRARDS_WISDOM])
        .library(P0, &[BEARS, FOREST, GIANT])
        .actions(&[
            ME.casts(names::GERRARDS_WISDOM),
            Resolve,
            stack(0),
            ME.life(20),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "When Lich's Mastery leaves the battlefield, you lose the game" does nothing while another
/// "You can't lose the game" holds ([CR 101.2]): "When a rule or effect allows or directs
/// something to happen, and another effect states that it can't happen, the 'can't' effect takes
/// precedence." With several opponents, only the player who loses leaves, and only that player
/// chooses.
///
/// [CR 101.2]: https://yawgatog.com/resources/magic-rules/#R1012
const LEAVES_THE_GAME: &[Scenario] = &[
    Scenario::new("A second Lich's Mastery keeps the loss of the first from happening")
        .battlefield(P0, &[MASTERY, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MASTERY])
        .actions(&[
            ME.casts(MASTERY),
            Resolve,
            ME.picks(MASTERY),
            ME.has(Zone::Graveyard, MASTERY, 1),
            stack(1),
            Resolve,
            ME.controls(MASTERY, 1),
            ME.life(20),
        ]),
    Scenario::new("One player of three loses with Lich's Mastery and the others play on")
        .interaction(&[
            BOLT,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[MOUNTAIN, WURM])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[MASTERY, BEARS])
        .battlefield(P2, &[GIANT])
        .actions(&[
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            Resolve,
            Player(P1).picks(BEARS),
            Player(P1).life(37),
            Resolve,
            Player(P0).controls(WURM, 1),
            Player(P2).controls(GIANT, 1),
            Player(P2).life(40),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MASTERY, EXILED_FOR_LIFE),
    (MASTERY, DRAWN_FOR_LIFE),
    (MASTERY, LEAVES_THE_GAME),
    (ADAMANTOISE, DAMAGE_STAYS),
    (ADAMANTOISE, REDIRECTED_FROM_PERMANENTS),
    (GREAT_POWER, REDIRECTED),
    (GREAT_POWER, ATTACHED),
    (SPINNERET, DEALS_AT_LEAST),
    (KRAVEN, GREATEST_DIES),
    (NEGATIVE, EXCHANGED),
    (LUCK, REVEALED),
    (FLAMECALLER, DEPARTED_SOURCE),
];
