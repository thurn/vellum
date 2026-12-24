// Generated from the card store by `just card header`: notes go below the end marker.
//! Hallowed Ground {1}{W}
//! Enchantment
//!
//! {W}{W}: Return target nonsnow land you control to its owner's hand.
// End of the generated card header.
// Provisional (unread f53ea60cb92e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HallowedGround
    .abilities(&[Ability::activated(Cost::mana(mana("{W}{W}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::Not(&Filter::Supertypes(Supertypes::SNOW)),
            ]),
        ))
        .effect(&return_to_hand(target()))])
    .card();
