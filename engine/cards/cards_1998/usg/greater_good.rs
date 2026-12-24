// Generated from the card store by `just card header`: notes go below the end marker.
//! Greater Good {2}{G}{G}
//! Enchantment
//!
//! Sacrifice a creature: Draw cards equal to the sacrificed creature's power, then discard three
//! cards.
// End of the generated card header.
// Provisional (unread 79c11849c47c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GreaterGood
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Types(
            Types::CREATURE,
        ))]))
        .effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
            discard(you(), 3),
        ])),
    ])
    .card();
