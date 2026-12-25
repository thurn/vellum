// Generated from the card store by `just card header`: notes go below the end marker.
//! Rat Colony {1}{B}
//! Creature — Rat, 2/1
//!
//! This creature gets +1/+0 for each other Rat you control.
//! A deck can have any number of cards named Rat Colony.
// End of the generated card header.
// Provisional (unread e406533e9a9e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RatColony
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Rat),
                    Filter::Whose(&Players::You),
                ])))),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::ANY_NUMBER_IN_DECK,
    ])
    .card();
