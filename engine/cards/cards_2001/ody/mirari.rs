// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirari {5}
//! Legendary Artifact
//!
//! Whenever you cast an instant or sorcery spell, you may pay {3}. If you do, copy that spell. You
//! may choose new targets for the copy.
// End of the generated card header.
// Provisional (unread 94c42a6dc970, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mirari
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                may_pay(you(), mana("{3}")),
                if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
            ],
        )),
    ])
    .card();
