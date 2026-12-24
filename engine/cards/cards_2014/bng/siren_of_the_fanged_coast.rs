// Generated from the card store by `just card header`: notes go below the end marker.
//! Siren of the Fanged Coast {3}{U}{U}
//! Creature — Siren, 1/1
//!
//! Flying
//! Tribute 3 (As this creature enters, an opponent of your choice may put three +1/+1 counters on
//! it.)
//! When this creature enters, if tribute wasn't paid, gain control of target creature.
// End of the generated card header.
// Provisional (unread d9d6e7b5e838, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SirenOfTheFangedCoast
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::tribute(3),
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::TributeNotPaid)
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .card();
