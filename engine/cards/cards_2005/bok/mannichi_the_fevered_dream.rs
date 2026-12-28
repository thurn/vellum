// Generated from the card store by `just card header`: notes go below the end marker.
//! Mannichi, the Fevered Dream {2}{R}
//! Legendary Creature — Spirit, 1/2
//!
//! {1}{R}: Switch each creature's power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MannichiTheFeveredDream
    .abilities(&[
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::SwitchPt],
            Duration::EndOfTurn,
        )),
    ])
    .card();
