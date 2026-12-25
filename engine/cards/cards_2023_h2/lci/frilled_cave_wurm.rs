// Generated from the card store by `just card header`: notes go below the end marker.
//! Frilled Cave-Wurm {3}{U}
//! Creature — Salamander Wurm, 2/5
//!
//! Descend 4 — This creature gets +2/+0 as long as there are four or more permanent cards in your
//! graveyard.
// End of the generated card header.
// Provisional (unread 8da6b22a05bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrilledCaveWurm
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Types(Types::PERMANENT),
            )),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Descend 4")])
    .card();
