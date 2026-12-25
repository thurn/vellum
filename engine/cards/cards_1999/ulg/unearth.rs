// Generated from the card store by `just card header`: notes go below the end marker.
//! Unearth {B}
//! Sorcery
//!
//! Return target creature card with mana value 3 or less from your graveyard to the battlefield.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread f8045e891d35, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Unearth
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_battlefield(target())),
        Ability::cycling(mana("{2}")),
    ])
    .card();
