// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Ruinblaster {2}{R}
//! Creature — Goblin Shaman, 2/1
//!
//! Kicker {R} (You may pay an additional {R} as you cast this spell.)
//! Haste
//! When this creature enters, if it was kicked, destroy target nonbasic land.
// End of the generated card header.
// Provisional (unread d9d5f450730b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinRuinblaster
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
            ]),
        ))
        .effect(&destroy(target()))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{R}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
