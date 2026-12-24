// Generated from the card store by `just card header`: notes go below the end marker.
//! Estwald Shieldbasher {3}{W}
//! Creature — Human Soldier, 4/2
//!
//! Whenever this creature attacks, you may pay {1}. If you do, it gains indestructible until end of
//! turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread 632cbdecded4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EstwaldShieldbasher
    .abilities(&[whenever_attacks(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(
            if_you_do(),
            &modify(
                this(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .card();
