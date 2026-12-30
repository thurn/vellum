// Generated from the card store by `just card header`: notes go below the end marker.
//! Oath of Lieges {1}{W}
//! Enchantment
//!
//! At the beginning of each player's upkeep, that player chooses target player who controls more
//! lands than they do and is their opponent. The first player may search their library for a basic
//! land card, put that card onto the battlefield, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The lands a player controls, read with that player as "you".
const LANDS: Amount = Amount::Count(&cards_in(
    Zone::Battlefield,
    &Players::You,
    Filter::Types(Types::LAND),
));

const BASIC_LAND: Filter = Filter::All(&[Filter::Supertypes(Supertypes::BASIC), land()]);

pub static CARD: CardDef = Printed::OathOfLieges
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .target(&TargetSpec::opponent_of_carried_with_more(&LANDS))
            .effect(&may(
                Players::ThatPlayer,
                &search(Players::ThatPlayer, BASIC_LAND, Found::OntoBattlefield),
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const OATH: &str = Card::OathOfLieges;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The upkeep player with fewer lands searches for a basic land")
            .battlefield(P0, &[OATH, Card::Plains, Card::Plains])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                THEM.yes(),
                THEM.picks_up_to(Card::Island),
                THEM.controls(Card::Island, 1),
                ME.controls(Card::Plains, 2),
            ]),
        Scenario::new("Nothing is targeted when no opponent has more lands")
            .battlefield(P0, &[OATH, Card::Plains])
            .battlefield(P1, &[Card::Island])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.controls(Card::Island, 1),
                THEM.has(Zone::Library, Card::Island, 1),
            ]),
        Scenario::new("The upkeep player picks an opponent with more lands among three")
            .seats(3)
            .battlefield(P0, &[OATH, Card::Plains, Card::Plains])
            .battlefield(P2, &[Card::Forest, Card::Forest])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                THEM.targets_player(Player(P2)),
                Resolve,
                THEM.yes(),
                THEM.picks_up_to(Card::Island),
                THEM.controls(Card::Island, 1),
            ]),
        Scenario::new("The lands are compared again as the ability resolves")
            .interaction(&[Card::StripMine])
            .battlefield(P0, &[OATH, Card::StripMine, Card::Plains])
            .battlefield(P1, &[Card::Island])
            .library(P0, &[Card::Plains, Card::Plains])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                advance_to(2, TurnStep::Upkeep),
                THEM.passes(),
                ME.activates(Card::StripMine, 1),
                ME.targets(Card::Plains),
                Resolve,
                THEM.has(Zone::Library, Card::Island, 2),
            ]),
    ];
}
