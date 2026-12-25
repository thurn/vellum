// Generated from the card store by `just card header`: notes go below the end marker.
//! Timberpack Wolf {1}{G}
//! Creature — Wolf, 2/2
//!
//! This creature gets +1/+1 for each other creature you control named Timberpack Wolf.
// End of the generated card header.
// Provisional (unread 73e7d76809eb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimberpackWolf
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Named("Timberpack Wolf"),
            ])))),
            &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Named("Timberpack Wolf"),
            ])))),
            PtSigns::Plus,
        )],
    })])
    .card();
