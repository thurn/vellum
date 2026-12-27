// Generated from the card store by `just card header`: notes go below the end marker.
//! Butcher of the Horde {1}{R}{W}{B}
//! Creature — Demon, 5/4
//!
//! Flying
//! Sacrifice another creature: This creature gains your choice of vigilance, lifelink, or haste
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ButcherOfTheHorde
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice_another(
            Filter::Types(Types::CREATURE),
        )]))
        .effect(&modify_by_choice(
            this(),
            &[
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::AddKeywords(Keywords::LIFELINK),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
