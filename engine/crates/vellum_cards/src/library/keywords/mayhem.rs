//! Casting a discarded card from the graveyard for its mayhem cost ([CR 702.187b]), printed or
//! granted, and playing a discarded land with mayhem ([CR 702.187c]).
//!
//! [CR 702.187c]: https://yawgatog.com/resources/magic-rules/#R702187c
//! [CR 702.187b]: https://yawgatog.com/resources/magic-rules/#R702187b

use vellum_card::{Castings, FaceIx, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const GOBLINOIDS: &str = names::RAGING_GOBLINOIDS;
const THRILL: &str = names::THRILL_OF_POSSIBILITY;
const NOTHING: &str = names::ONE_WITH_NOTHING;

/// The cast of Raging Goblinoids for its mayhem cost.
const MAYHEM: Action = Action::Cast {
    player: P0,
    card: GOBLINOIDS,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// Whether player 0 may cast Raging Goblinoids from their graveyard now.
const fn castable(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Graveyard,
        card: GOBLINOIDS,
        available,
    })
}

pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("Raging Goblinoids is discarded by a spell and cast for {2}{R}")
        .interaction(&[NOTHING])
        .hand(P0, &[NOTHING, GOBLINOIDS])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.casts(NOTHING),
            Resolve,
            ME.has(Zone::Graveyard, GOBLINOIDS, 1),
            MAYHEM,
            Resolve,
            ME.controls(GOBLINOIDS, 1),
            ME.pt(GOBLINOIDS, 5, 4),
            ME.has(Zone::Graveyard, GOBLINOIDS, 0),
        ]),
    Scenario::new("Raging Goblinoids discarded to pay a cost is cast for its mayhem cost")
        .interaction(&[THRILL])
        .hand(P0, &[THRILL, GOBLINOIDS])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.casts(THRILL),
            Resolve,
            ME.has(Zone::Graveyard, GOBLINOIDS, 1),
            MAYHEM,
            Resolve,
            ME.controls(GOBLINOIDS, 1),
        ]),
    Scenario::new("Raging Goblinoids that nobody discarded is not cast from the graveyard")
        // The instant in hand has player 0 asked what to do at all.
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 5])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .graveyard(P0, &[GOBLINOIDS])
        .actions(&[castable(false)]),
];

const BEARS: &str = names::GRIZZLY_BEARS;
const GOBLIN: &[Permanent] = &[
    Permanent::new(names::NORMAN_OSBORN).transformed(),
    Permanent::new(names::SWAMP),
    Permanent::new(names::FOREST),
];

/// The cast of `card` with the mayhem an effect grants it.
const fn granted(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::GRANTED_MAYHEM,
    }
}

/// Mayhem that Green Goblin grants, and its lower cost for spells cast from a graveyard, which
/// takes nothing from the colored part.
pub const GRANTED_SCENARIOS: &[Scenario] = &[
    Scenario::new("Green Goblin has a discarded card cast for its mana cost less two generic mana")
        .interaction(&[NOTHING, names::LLANOWAR_ELVES])
        .hand(P0, &[NOTHING, BEARS])
        // A card nobody discarded lies beside it. XMage records discards only once some card
        // has mayhem, which Green Goblin gives this one before the discard.
        .graveyard(P0, &[props::VANILLA.card])
        .permanents(P0, GOBLIN)
        .actions(&[
            ME.casts(NOTHING),
            Resolve,
            granted(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(names::FOREST, 1),
        ]),
    Scenario::new("Green Goblin offers no card that nobody discarded this turn")
        .interaction(&[names::DARK_RITUAL])
        .hand(P0, &[names::DARK_RITUAL])
        .graveyard(P0, &[BEARS])
        .permanents(P0, GOBLIN)
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Graveyard,
            card: BEARS,
            available: false,
        })]),
    Scenario::new("Green Goblin lowers no cost of a spell cast from hand")
        // The Elves have player 0 asked what to do at all.
        .interaction(&[names::LLANOWAR_ELVES])
        .hand(P0, &[BEARS, names::LLANOWAR_ELVES])
        .permanents(
            P0,
            &[
                Permanent::new(names::NORMAN_OSBORN).transformed(),
                Permanent::new(names::FOREST),
            ],
        )
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: BEARS,
            available: false,
        })]),
];

/// Green Goblin's reduction, exactly: a discarded creature card that costs {3}{R} costs {1}{R},
/// and a spell an opponent casts from their own graveyard costs what it did.
pub const REDUCTION_SCENARIOS: &[Scenario] = &[
    Scenario::new("Green Goblin takes no more than two generic mana from a cost")
        .interaction(&[NOTHING, names::LLANOWAR_ELVES])
        .hand(P0, &[NOTHING, names::HILL_GIANT])
        .graveyard(P0, &[props::VANILLA.card])
        .permanents(
            P0,
            &[
                Permanent::new(names::NORMAN_OSBORN).transformed(),
                Permanent::new(names::SWAMP),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
            ],
        )
        .actions(&[
            ME.casts(NOTHING),
            Resolve,
            granted(names::HILL_GIANT),
            Resolve,
            ME.controls(names::HILL_GIANT, 1),
            ME.tapped(names::MOUNTAIN, 2),
        ]),
    Scenario::new("Green Goblin lowers no cost of an opponent's spell from their graveyard")
        .interaction(&[names::THINK_TWICE, names::DARK_RITUAL])
        .at(2, P1, TurnStep::PrecombatMain)
        .permanents(P0, &[Permanent::new(names::NORMAN_OSBORN).transformed()])
        .battlefield(P1, &[names::ISLAND, names::SWAMP])
        .graveyard(P1, &[names::THINK_TWICE])
        .hand(P1, &[names::DARK_RITUAL])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P1,
            zone: Zone::Graveyard,
            card: names::THINK_TWICE,
            available: false,
        })]),
];

const OSCORP: &str = names::OSCORP_INDUSTRIES;

/// Mayhem without a cost: the discarded land is played from the graveyard as the turn's land.
pub const LAND_SCENARIOS: &[Scenario] = &[
    Scenario::new("Oscorp Industries is discarded and played from the graveyard for 2 life")
        .interaction(&[NOTHING])
        .hand(P0, &[NOTHING, OSCORP])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .actions(&[
            ME.casts(NOTHING),
            Resolve,
            ME.has(Zone::Graveyard, OSCORP, 1),
            ME.plays(OSCORP),
            Resolve,
            ME.controls(OSCORP, 1),
            ME.tapped(OSCORP, 1),
            ME.life(18),
        ]),
    Scenario::new("Oscorp Industries costs no life as another land enters from a graveyard")
        .interaction(&[NOTHING])
        .hand(P0, &[NOTHING, OSCORP])
        .battlefield(P0, &[names::SWAMP, names::SWAMP, OSCORP])
        .actions(&[
            ME.casts(NOTHING),
            Resolve,
            ME.plays(OSCORP),
            Resolve,
            ME.controls(OSCORP, 2),
            ME.life(18),
        ]),
    Scenario::new("Oscorp Industries played from the hand costs no life")
        .hand(P0, &[OSCORP])
        .actions(&[ME.plays(OSCORP), ME.controls(OSCORP, 1), ME.life(20)]),
];

const QUICKSAND: &str = names::SANDMANS_QUICKSAND;

/// A 5/6.
const DJINN: &str = names::MAHAMOTI_DJINN;

/// "If this spell's mayhem cost was paid, ... instead": one of the two instructions happens.
pub const INSTEAD_SCENARIOS: &[Scenario] = &[
    Scenario::new("Sandman's Quicksand cast for its mayhem cost spares its caster's creatures")
        .interaction(&[NOTHING])
        .hand(P0, &[NOTHING, QUICKSAND])
        .battlefield(
            P0,
            &[
                BEARS,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(NOTHING),
            Resolve,
            Action::Cast {
                player: P0,
                card: QUICKSAND,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.controls(BEARS, 1),
            ME.pt(BEARS, 2, 2),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Sandman's Quicksand for its mayhem cost gives -2/-2 until end of turn")
        .interaction(&[NOTHING])
        .hand(P0, &[NOTHING, QUICKSAND])
        .battlefield(P0, &[names::SWAMP; 6])
        .battlefield(P1, &[DJINN])
        .actions(&[
            ME.casts(NOTHING),
            Resolve,
            Action::Cast {
                player: P0,
                card: QUICKSAND,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            THEM.pt(DJINN, 3, 4),
            advance_to(2, TurnStep::Upkeep),
            THEM.pt(DJINN, 5, 6),
        ]),
    Scenario::new("Sandman's Quicksand cast from the hand weakens every creature")
        .hand(P0, &[QUICKSAND])
        .battlefield(P0, &[BEARS, names::SWAMP, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(QUICKSAND),
            Resolve,
            ME.controls(BEARS, 0),
            THEM.controls(BEARS, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GOBLINOIDS, SCENARIOS),
    (names::NORMAN_OSBORN, GRANTED_SCENARIOS),
    (names::NORMAN_OSBORN, REDUCTION_SCENARIOS),
    (names::OSCORP_INDUSTRIES, LAND_SCENARIOS),
    (names::SANDMANS_QUICKSAND, INSTEAD_SCENARIOS),
];
