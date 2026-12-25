// Generated from the card store by `just card header`: notes go below the end marker.
//! Rune of Protection: Artifacts {1}{W}
//! Enchantment
//!
//! {W}: The next time an artifact source of your choice would deal damage to you this turn, prevent
//! that damage.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread e1c08fb9374e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuneOfProtectionArtifacts
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&prevent_damage(
            Recipients::Players(you()),
            Prevention::NextTime,
            Some(&Filter::Types(Types::ARTIFACT)),
            PreventSide::To,
            false,
        )),
        Ability::cycling(mana("{2}")),
    ])
    .card();
