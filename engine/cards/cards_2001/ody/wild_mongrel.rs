// Generated from the card store by `just card header`: notes go below the end marker.
//! Wild Mongrel {1}{G}
//! Creature — Dog, 2/2
//!
//! Discard a card: This creature gets +1/+1 and becomes the color of your choice until end of turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WildMongrel
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::discard(Filter::Any)])).effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::Chosen {
                    kind: ChosenKind::Color,
                    set: true,
                },
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
