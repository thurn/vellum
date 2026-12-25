// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Iconoclast {1}{G}
//! Creature — Elf, 3/2
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Trample
//! When this creature enters, if it was kicked, it gets +1/+1 and gains haste until end of turn.
// End of the generated card header.
// Provisional (unread 51067ef6916e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaIconoclast
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&modify(
            this(),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::HASTE),
            ],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
