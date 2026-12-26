// Generated from the card store by `just card header`: notes go below the end marker.
//! Dusk {2}{W}{W}
//! Sorcery
//!
//! Destroy all creatures with power 3 or greater.
//!
//! Dawn {3}{W}{W}
//! Sorcery
//!
//! Aftermath (Cast this spell only from your graveyard. Then exile it.)
//! Return all creature cards with power 2 or less from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DuskDawn,
    PrintedShape::Dusk,
    &[
        Printed::Dusk.abilities(&[Ability::spell().effect(&destroy(permanents(Filter::All(&[
            creature(),
            power_at_least(3),
        ]))))]),
        Printed::Dawn
            .abilities(&[Ability::spell().effect(&return_to_hand(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::All(&[creature(), power_at_most(2)]),
            )))])
            .casting(&[CastingOption::Aftermath]),
    ],
);
