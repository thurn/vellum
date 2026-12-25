// Generated from the card store by `just card header`: notes go below the end marker.
//! Deftblade Elite {W}
//! Creature — Human Soldier, 1/1
//!
//! Provoke (Whenever this creature attacks, you may have target creature defending player controls
//! untap and block it if able.)
//! {1}{W}: Prevent all combat damage that would be dealt to and dealt by this creature this turn.
// End of the generated card header.
// Provisional (unread 506d4641a7b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeftbladeElite
    .abilities(&[
        Ability::PROVOKE,
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&prevent_damage(
            Recipients::Permanents(this()),
            Prevention::All,
            None,
            PreventSide::ToAndBy,
            true,
        )),
    ])
    .card();
