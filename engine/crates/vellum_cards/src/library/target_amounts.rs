//! Targets compared with a number the ability reads from the game
//! ([`vellum_card::StatValue::Amount`]): "with lesser mana value" than the creature it triggered
//! on, "with mana value equal to the number of coin counters on this artifact", and "other than
//! that creature" ([`vellum_card::TargetSpec::other_than_that`]). Also the toughness of an
//! object that has moved: of a card an effect returned, and of an exploited creature.

use vellum_card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const CLEMENT: &str = names::CLEMENT_THE_WORRYWORT;
const SAVIOR: &str = names::JACKDAW_SAVIOR;
const WELL: &str = names::WISHING_WELL;
const RECRUIT: &str = names::PAWPATCH_RECRUIT;
const BOLT: &str = names::LIGHTNING_BOLT;
const EMERGENCE: &str = names::SQUIRMING_EMERGENCE;
const RENEWAL: &str = names::FOUL_RENEWAL;
const PROFANER: &str = names::PROFANER_OF_THE_DEAD;
const BETOR: &str = names::BETOR_ANCESTORS_VOICE;
const OOZE: &str = names::SCAVENGING_OOZE;
/// Toughness 1.
const ELVES: &str = names::LLANOWAR_ELVES;
/// Toughness 3.
const GIANT: &str = names::HILL_GIANT;
const SOLDIER: &str = "Soldier Token";
/// Mana value 2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// Mana value 5, with flying.
const ANGEL: &str = names::SERRA_ANGEL;

/// Casts `card`, which the resolving ability offers.
const fn offered(card: &'static str) -> Action {
    ME.answers(
        DecisionKind::CastOffer,
        Pick::Cast {
            card,
            face: FaceIx::FRONT,
            costs: Castings::NONE,
        },
    )
}

/// Clement has mana value 3, so of a creature with mana value 2 and one with 5 it may return the
/// first.
const ENTERED: &[Scenario] =
    &[
        Scenario::new("Clement returns a creature with lesser mana value than his own")
            .interaction(&[ANGEL])
            .hand(P0, &[CLEMENT])
            .battlefield(
                P0,
                &[names::ISLAND, names::FOREST, names::FOREST, BEARS, ANGEL],
            )
            .actions(&[
                ME.casts(CLEMENT),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
                ME.controls(ANGEL, 1),
                ME.controls(CLEMENT, 1),
            ]),
    ];

/// The creature has left the battlefield when the ability triggers, so its mana value there is
/// read. A ruling of 2024-07-26: "Use the mana value of that creature as it last existed on the
/// battlefield to determine which creature cards in your graveyard are legal targets for that
/// ability."
const DIED: &[Scenario] =
    &[
        Scenario::new("Jackdaw Savior returns a creature card with lesser mana value as it dies")
            .interaction(&[BOLT, ANGEL])
            .hand(P0, &[BOLT])
            .battlefield(P0, &[names::MOUNTAIN, SAVIOR])
            .graveyard(P0, &[BEARS, ANGEL])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(SAVIOR),
                Resolve,
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Graveyard, ANGEL, 1),
                ME.has(Zone::Graveyard, SAVIOR, 1),
            ]),
    ];

/// One counter allows a card with mana value 1, still once the artifact has left.
const COUNTED: &[Scenario] = &[
    Scenario::new("Wishing Well casts a spell with mana value equal to its coin counters")
        .interaction(&[BOLT, names::DIVINATION])
        .battlefield(P0, &[WELL])
        .graveyard(P0, &[BOLT, names::DIVINATION])
        .actions(&[
            ME.activates(WELL, 0),
            Resolve,
            ME.counters(WELL, CounterKind::Coin, 1),
            Resolve,
            offered(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Graveyard, names::DIVINATION, 1),
        ]),
    Scenario::new("Wishing Well destroyed in response still had one coin counter")
        .interaction(&[BOLT, names::DIVINATION, names::SHATTER])
        .battlefield(P0, &[WELL, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::SHATTER])
        .graveyard(P0, &[BOLT, names::DIVINATION])
        .actions(&[
            ME.activates(WELL, 0),
            Resolve,
            ME.casts(names::SHATTER),
            Resolve,
            ME.has(Zone::Graveyard, WELL, 1),
            Resolve,
            offered(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Wishing Well destroyed before it gets a coin counter casts nothing")
        .interaction(&[BOLT, names::SHATTER])
        .permanents(P0, &[Permanent::new(WELL).counters(CounterKind::Coin, 1)])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[names::SHATTER])
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.activates(WELL, 0),
            ME.casts(names::SHATTER),
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("Wishing Well with two coin counters casts a spell with mana value 3")
        .interaction(&[BOLT, names::DIVINATION])
        .permanents(P0, &[Permanent::new(WELL).counters(CounterKind::Coin, 2)])
        .graveyard(P0, &[BOLT, names::DIVINATION])
        .library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
        .actions(&[
            ME.activates(WELL, 0),
            Resolve,
            Resolve,
            offered(names::DIVINATION),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.has(Zone::Exile, names::DIVINATION, 1),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
];

/// The creature that became the target is no legal target itself.
const OTHER: &[Scenario] =
    &[
        Scenario::new("Pawpatch Recruit puts a counter on another creature than the one targeted")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[RECRUIT, BEARS])
            .battlefield(P1, &[names::MOUNTAIN])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(BEARS),
                Resolve,
                ME.counters(RECRUIT, CounterKind::PlusOne, 1),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];

/// Squirming Emergence's "nonland permanent card in your graveyard with mana value less than
/// or equal to the number of permanent cards in your graveyard". The count is read as the
/// target is chosen and again as the spell resolves ([CR 608.2b]).
///
/// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
const PERMANENT_CARDS: &[Scenario] = &[
    // Serra Angel counts itself: four Forests and it make five, its mana value.
    Scenario::new("Squirming Emergence's target counts itself among your permanent cards")
        .battlefield(P0, &[names::SWAMP, names::FOREST, names::FOREST])
        .hand(P0, &[EMERGENCE])
        .graveyard(
            P0,
            &[
                ANGEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[ME.casts(EMERGENCE), Resolve, ME.controls(ANGEL, 1)]),
    // Instant cards are not permanent cards, so there are four, one short of the Angel.
    Scenario::new("Squirming Emergence does not count instant cards")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::SWAMP, names::FOREST, names::FOREST])
        .hand(P0, &[EMERGENCE])
        .graveyard(
            P0,
            &[ANGEL, BEARS, names::FOREST, names::FOREST, BOLT, BOLT],
        )
        .actions(&[
            ME.casts(EMERGENCE),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, ANGEL, 1),
        ]),
    // Scavenging Ooze exiles a Forest in response, so four permanent cards are left and the
    // Angel is no legal target any more.
    Scenario::new("Squirming Emergence's target is illegal once the count falls")
        .interaction(&[names::SCAVENGING_OOZE])
        .battlefield(P0, &[names::SWAMP, names::FOREST, names::FOREST])
        .hand(P0, &[EMERGENCE])
        .graveyard(
            P0,
            &[
                ANGEL,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .battlefield(P1, &[names::SCAVENGING_OOZE, names::FOREST])
        .actions(&[
            ME.casts(EMERGENCE),
            THEM.activates(names::SCAVENGING_OOZE, 0),
            THEM.targets(names::FOREST),
            Resolve,
            ME.has(Zone::Graveyard, ANGEL, 1),
            ME.controls(ANGEL, 0),
        ]),
];

/// Foul Renewal's "-X/-X until end of turn, where X is the toughness of the card returned this
/// way". A ruling of 2015-02-25: "If the creature card in your graveyard becomes an illegal
/// target, the creature on the battlefield will be unaffected as there is no “card returned this
/// way.”" One that loses only its second target still returns the card.
const RETURNED: &[Scenario] = &[
    Scenario::new("Foul Renewal shrinks by the toughness of the card it returns")
        .hand(P0, &[RENEWAL])
        .battlefield(P0, &[names::SWAMP; 4])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[ANGEL])
        .actions(&[
            ME.casts(RENEWAL),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            THEM.pt(ANGEL, 2, 2),
        ]),
    Scenario::new("Foul Renewal shrinks nothing once its card has left the graveyard")
        .interaction(&[OOZE])
        .hand(P0, &[RENEWAL])
        .battlefield(P0, &[names::SWAMP; 4])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[OOZE, names::FOREST, ANGEL])
        .actions(&[
            ME.casts(RENEWAL),
            ME.targets(ANGEL),
            THEM.activates(OOZE, 0),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            THEM.pt(ANGEL, 4, 4),
        ]),
    Scenario::new("Foul Renewal still returns its card once the creature has died")
        .interaction(&[BOLT])
        .hand(P0, &[RENEWAL])
        .battlefield(P0, &[names::SWAMP; 4])
        .graveyard(P0, &[ANGEL])
        .battlefield(P1, &[names::MOUNTAIN, BEARS])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(RENEWAL),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            ME.has(Zone::Hand, ANGEL, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// Profaner of the Dead's "creatures your opponents control with toughness less than the
/// exploited creature's toughness", which reads that creature as it last was on the battlefield
/// (see [CR 608.2h]).
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const EXPLOITED: &[Scenario] = &[
    Scenario::new("Profaner of the Dead returns each opponent's creatures with less toughness")
        .seats(3)
        .interaction(&[ELVES, GIANT])
        .hand(P0, &[PROFANER])
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                BEARS,
                ELVES,
            ],
        )
        .battlefield(P1, &[ELVES, BEARS])
        .battlefield(P2, &[ELVES, GIANT])
        .actions(&[
            ME.casts(PROFANER),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            Resolve,
            THEM.has(Zone::Hand, ELVES, 1),
            Player(P2).has(Zone::Hand, ELVES, 1),
            THEM.controls(BEARS, 1),
            Player(P2).controls(GIANT, 1),
            ME.controls(ELVES, 1),
        ]),
    Scenario::new("Profaner of the Dead reads the toughness of a pumped token it exploited")
        .interaction(&[GIANT, names::RAISE_THE_ALARM])
        .hand(P0, &[PROFANER])
        // The card that makes the token a setup can name.
        .graveyard(P0, &[names::RAISE_THE_ALARM])
        .battlefield(P0, &[names::ISLAND; 4])
        .permanents(
            P0,
            &[Permanent::token(SOLDIER).counters(CounterKind::PlusOne, 2)],
        )
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            ME.casts(PROFANER),
            Resolve,
            Resolve,
            ME.picks_up_to(SOLDIER),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
    Scenario::new("Profaner of the Dead that exploits itself returns creatures with less than 3")
        .interaction(&[GIANT])
        .hand(P0, &[PROFANER])
        .battlefield(P0, &[names::ISLAND; 4])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            ME.casts(PROFANER),
            Resolve,
            Resolve,
            ME.picks_up_to(PROFANER),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
    // Its card in the graveyard has toughness 2, and then is not there at all.
    Scenario::new("Profaner of the Dead remembers the toughness of a card that has left")
        .interaction(&[OOZE, GIANT])
        .hand(P0, &[PROFANER])
        .battlefield(P0, &[names::ISLAND; 4])
        .permanents(
            P0,
            &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P1, &[OOZE, names::FOREST, BEARS, GIANT])
        .actions(&[
            ME.casts(PROFANER),
            Resolve,
            Resolve,
            ME.picks_up_to(BEARS),
            THEM.activates(OOZE, 0),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
];

/// Life lost by the ability's controller this turn bounds the graveyard target's mana value;
/// life lost by an opponent does not count.
const LIFE_LOST: &[Scenario] = &[
    Scenario::new("Betor returns a creature card with mana value at most the life you lost")
        .interaction(&[BOLT, ANGEL])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[names::MOUNTAIN])
        .permanents(P0, &[Permanent::new(BETOR).tapped()])
        .graveyard(P0, &[BEARS, ANGEL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(17),
            advance_to(1, TurnStep::PostcombatMain),
            ME.passes(),
            ME.target_count(1),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Graveyard, ANGEL, 1),
        ]),
    Scenario::new("Betor ignores life lost by an opponent when bounding its graveyard target")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[names::MOUNTAIN])
        .permanents(P0, &[Permanent::new(BETOR).tapped()])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CLEMENT, ENTERED),
    (SAVIOR, DIED),
    (WELL, COUNTED),
    (RECRUIT, OTHER),
    (EMERGENCE, PERMANENT_CARDS),
    (RENEWAL, RETURNED),
    (PROFANER, EXPLOITED),
    (BETOR, LIFE_LOST),
];
