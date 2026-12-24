// Generated from the card store by `just card header`: notes go below the end marker.
//! Citanul Woodreaders {2}{G}
//! Creature — Human Druid, 1/4
//!
//! Kicker {2}{G} (You may pay an additional {2}{G} as you cast this spell.)
//! When this creature enters, if it was kicked, draw two cards.
// End of the generated card header.
// Provisional (unread 605f78a16e22, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CitanulWoodreaders
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&draw(you(), 2))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
