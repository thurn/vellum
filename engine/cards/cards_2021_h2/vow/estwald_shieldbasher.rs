// Generated from the card store by `just card header`: notes go below the end marker.
//! Estwald Shieldbasher {3}{W}
//! Creature — Human Soldier, 4/2
//!
//! Whenever this creature attacks, you may pay {1}. If you do, it gains indestructible until end of
//! turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 632cbdecded4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
