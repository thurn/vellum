// Generated from the card store by `just card header`: notes go below the end marker.
//! Spectacular Spider-Man {1}{W}
//! Legendary Creature — Spider Human Hero, 3/2
//!
//! Flash
//! {1}: Spectacular Spider-Man gains flying until end of turn.
//! {1}, Sacrifice Spectacular Spider-Man: Creatures you control gain hexproof and indestructible
//! until end of turn.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpectacularSpiderMan
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[])).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FLYING)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::SACRIFICE])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(
                Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .card();
