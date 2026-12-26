// Generated from the card store by `just card header`: notes go below the end marker.
//! Vile Manifestation {1}{B}
//! Creature — Horror, 0/4
//!
//! This creature gets +1/+0 for each card with cycling in your graveyard.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VileManifestation
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::HasCycling,
                )),
                &Amount::Fixed(0),
                PtSigns::Plus,
            )],
        }),
        Ability::cycling(mana("{2}")),
    ])
    .card();
