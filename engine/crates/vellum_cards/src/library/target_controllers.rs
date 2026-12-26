//! "This spell costs {3} less to cast if it targets a creature whose controller has eight or more
//! cards in their graveyard.": the graveyard of the target's controller decides, once the target
//! is chosen. With Lullmage's Domination, which takes "target creature with mana value X".

use vellum_engine::Zone;
use vellum_scenario::{Action, Assertion, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const DOMINATION: &str = names::LULLMAGES_DOMINATION;
const ISLAND: &str = names::ISLAND;
/// A creature with mana value 2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// Another creature with mana value 2.
const WATCHWOLF: &str = props::GREEN_WHITE_CREATURE.card;
/// A creature with mana value 3.
const GEIST: &str = props::FLIER.card;
/// A creature with mana value 4.
const GIANT: &str = names::HILL_GIANT;
/// "Each instant and sorcery card in your graveyard has flashback. The flashback cost is equal to
/// that card's mana cost."
const LIER: &str = names::LIER_DISCIPLE_OF_THE_DROWNED;

/// A creature for {0}, which gives its owner something to do, so that they get priority.
const FREE: &str = props::COLORLESS_CREATURE.card;

/// Whether player 0 can cast Lullmage's Domination from `zone` now.
const fn castable_from(zone: Zone, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone,
        card: DOMINATION,
        available,
    })
}

/// The target is chosen before the cost is found ([CR 601.2f]): "The player determines the total
/// cost of the spell." Only generic mana is reduced, and never below none, so with X less than 3
/// the spell still costs {U}{U}{U}. X keeps its value.
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub const EIGHT_IN_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Eight cards in the target's controller's graveyard pay for an X of 3")
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[GEIST])
        .graveyard(P1, &[ISLAND; 8])
        .hand(P0, &[DOMINATION])
        .actions(&[
            ME.casts(DOMINATION),
            ME.tapped(ISLAND, 3),
            Resolve,
            ME.controls(GEIST, 1),
        ]),
    Scenario::new("Seven cards in the target's controller's graveyard take nothing off")
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[GEIST])
        .graveyard(P1, &[ISLAND; 7])
        .hand(P0, &[DOMINATION])
        .actions(&[
            ME.casts(DOMINATION),
            ME.tapped(ISLAND, 6),
            Resolve,
            ME.controls(GEIST, 1),
        ]),
    Scenario::new("An X of 2 leaves the three blue mana to pay")
        .battlefield(P0, &[ISLAND; 5])
        .battlefield(P1, &[BEARS])
        .graveyard(P1, &[ISLAND; 8])
        .hand(P0, &[DOMINATION])
        .actions(&[
            ME.casts(DOMINATION),
            ME.tapped(ISLAND, 3),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("An X of 4 costs one generic mana")
        .interaction(&[GIANT])
        .battlefield(P0, &[ISLAND; 5])
        .battlefield(P1, &[GIANT])
        .graveyard(P1, &[ISLAND; 9])
        .hand(P0, &[DOMINATION])
        .actions(&[
            ME.casts(DOMINATION),
            ME.tapped(ISLAND, 4),
            Resolve,
            ME.controls(GIANT, 1),
        ]),
    Scenario::new("Three lands can't pay for an X of 3 with seven cards in the graveyard")
        .battlefield(P0, &[ISLAND; 3])
        .battlefield(P1, &[GEIST])
        .graveyard(P1, &[ISLAND; 7])
        .hand(P0, &[DOMINATION, FREE])
        .actions(&[castable_from(Zone::Hand, false)]),
    Scenario::new("The caster's own eight cards don't help to take an opponent's creature")
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[GEIST])
        .graveyard(P0, &[ISLAND; 8])
        .hand(P0, &[DOMINATION])
        .actions(&[
            ME.casts(DOMINATION),
            ME.tapped(ISLAND, 6),
            Resolve,
            ME.controls(GEIST, 1),
        ]),
    Scenario::new("Only the creature of the player with eight cards can be paid for")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEARS])
        .battlefield(P1, &[WATCHWOLF])
        .graveyard(P1, &[ISLAND; 8])
        .hand(P0, &[DOMINATION])
        .actions(&[
            ME.casts(DOMINATION),
            ME.tapped(ISLAND, 3),
            Resolve,
            ME.controls(WATCHWOLF, 1),
            THEM.controls(WATCHWOLF, 0),
        ]),
];

/// The spell leaves the graveyard before its cost is found ([CR 601.2a]): "a player first moves
/// that card (or that copy of a card) from where it is to the stack." So a spell cast from the
/// graveyard of the player whose creature it targets is not one of the eight cards there.
///
/// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
pub const CAST_FROM_THAT_GRAVEYARD: &[Scenario] = &[
    Scenario::new("The spell itself isn't one of the eight cards in its caster's graveyard")
        .interaction(&[LIER])
        .battlefield(P0, &[LIER, GEIST, ISLAND, ISLAND, ISLAND])
        .graveyard(
            P0,
            &[
                DOMINATION, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[FREE])
        .actions(&[castable_from(Zone::Graveyard, false)]),
    Scenario::new("Eight other cards in the caster's graveyard pay for their own creature")
        .interaction(&[LIER])
        .battlefield(P0, &[LIER, GEIST, ISLAND, ISLAND, ISLAND])
        .graveyard(
            P0,
            &[
                DOMINATION, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .actions(&[
            ME.casts(DOMINATION),
            ME.tapped(ISLAND, 3),
            Resolve,
            ME.controls(GEIST, 1),
        ]),
];

/// Another opponent's eight cards don't count for a creature they don't control.
pub const ANOTHER_OPPONENTS_EIGHT: &[Scenario] = &[
    POD.titled("Another opponent's eight cards take nothing off")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[GEIST])
        .graveyard(P2, &[ISLAND; 8])
        .hand(P0, &[DOMINATION])
        .actions(&[
            Player(P0).casts(DOMINATION),
            Player(P0).tapped(ISLAND, 6),
            Resolve,
            Player(P0).controls(GEIST, 1),
        ]),
    POD.titled("The opponent with eight cards loses a creature for three less")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[ISLAND; 6])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[GEIST])
        .graveyard(P2, &[ISLAND; 8])
        .hand(P0, &[DOMINATION])
        .actions(&[
            Player(P0).casts(DOMINATION),
            Player(P0).x(3),
            Player(P0).tapped(ISLAND, 3),
            Resolve,
            Player(P0).controls(GEIST, 1),
            Player(P1).controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card whose cost they show, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DOMINATION, EIGHT_IN_GRAVEYARD),
    (DOMINATION, CAST_FROM_THAT_GRAVEYARD),
    (DOMINATION, ANOTHER_OPPONENTS_EIGHT),
];
