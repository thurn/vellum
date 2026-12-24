// Generated from the card store by `just card header`: notes go below the end marker.
//! Wispmare {2}{W}
//! Creature — Elemental, 1/3
//!
//! Flying
//! When this creature enters, destroy target enchantment.
//! Evoke {W} (You may cast this spell for its evoke cost. If you do, it's sacrificed when it
//! enters.)
// End of the generated card header.
// Provisional (unread 4763f3938df2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wispmare
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
        Ability::evoke(),
    ])
    .casting(&[CastingOption::Evoke {
        cost: mana("{W}"),
        parts: &[],
    }])
    .card();
