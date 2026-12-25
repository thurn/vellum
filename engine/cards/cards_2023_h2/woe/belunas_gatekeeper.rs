// Generated from the card store by `just card header`: notes go below the end marker.
//! Beluna's Gatekeeper {5}{U}
//! Creature — Giant Soldier, 6/5
//!
//! Entry Denied {1}{U}
//! Sorcery — Adventure
//!
//! Return target creature you don't control with mana value 3 or less to its owner's hand. (Then
//! exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Provisional (unread c1fc21ead95e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BelunasGatekeeper,
    PrintedShape::BelunasGatekeeper,
    &[
        Printed::BelunasGatekeeper,
        Printed::EntryDenied.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                    mana_value_at_most(3),
                ]),
            ))
            .effect(&return_to_hand(target()))]),
    ],
);
