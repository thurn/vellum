// Generated from the card store by `just card header`: notes go below the end marker.
//! Sea God's Scorn {4}{U}{U}
//! Sorcery
//!
//! Return up to three target creatures and/or enchantments to their owners' hands.
// End of the generated card header.
// Provisional (unread 15c7afae6ab8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeaGodsScorn
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
