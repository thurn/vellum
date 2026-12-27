// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistfire Adept {3}{U}
//! Creature — Human Monk, 3/3
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! Whenever you cast a noncreature spell, target creature gains flying until end of turn.
// End of the generated card header.
// Provisional (unread a993a885a6bc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistfireAdept
    .abilities(&[
        Ability::prowess(),
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
