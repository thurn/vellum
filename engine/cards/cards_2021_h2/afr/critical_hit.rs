// Generated from the card store by `just card header`: notes go below the end marker.
//! Critical Hit {1}{R}
//! Instant
//!
//! Target creature gains double strike until end of turn.
//! When you roll a natural 20, return this card from your graveyard to your hand. (A natural 20 is
//! a roll that displays 20 on the die.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CriticalHit
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::rolled_natural(Players::You, 20))
            .in_zones(ZoneSet::GRAVEYARD)
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DECK: &str = Card::TheDeckOfManyThings;
    const ROLLER: &str = Card::ArcaneInvestigator;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Critical Hit returns to its owner's hand on a natural 20 only")
            .interaction(&[ROLLER])
            .rolls(&[19, 20])
            .battlefield(P0, &[ROLLER])
            .permanents(P0, &[Permanent::new(Card::Island); 12])
            .graveyard(P0, &[Card::CriticalHit])
            .library(P0, &[Card::Plains])
            .actions(&[
                ME.activates(ROLLER, 0),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, Card::CriticalHit, 1),
                ME.activates(ROLLER, 0),
                Resolve,
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::CriticalHit, 1),
            ]),
        // The natural result is what the die shows before the hand is subtracted from it.
        Scenario::new("Critical Hit returns on a natural 20 that a hand of cards lowers")
            .interaction(&[DECK])
            .rolls(&[20])
            .battlefield(P0, &[DECK])
            .permanents(P0, &[Permanent::new(Card::Island); 2])
            .hand(P0, &[Card::Island])
            .graveyard(P0, &[Card::CriticalHit])
            .library(P0, &[Card::Plains, Card::Swamp])
            .actions(&[
                ME.activates(DECK, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
                stack(1),
                Resolve,
                ME.has(Zone::Hand, Card::CriticalHit, 1),
            ]),
    ];
}
