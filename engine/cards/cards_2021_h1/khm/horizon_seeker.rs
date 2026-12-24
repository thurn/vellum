// Generated from the card store by `just card header`: notes go below the end marker.
//! Horizon Seeker {2}{G}
//! Creature — Human Warrior, 3/2
//!
//! Boast — {1}{G}: Search your library for a basic land card, reveal it, put it into your hand,
//! then shuffle. (Activate only if this creature attacked this turn and only once each turn.)
// End of the generated card header.
// Provisional (unread dfef18daafb4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorizonSeeker
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{G}")))
        .boast()
        .effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::RevealToHand,
        ))])
    .card();
