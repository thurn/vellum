// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Protection: Artifacts {1}{W}
//! Enchantment
//!
//! {2}: The next time an artifact source of your choice would deal damage to you this turn, prevent
//! that damage.
// End of the generated card header.
// Provisional (unread 602849b0a0ed, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircleOfProtectionArtifacts
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}"))).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::NextTime,
            Some(&Filter::Types(Types::ARTIFACT)),
            PreventSide::To,
            false,
        )),
    ])
    .card();
