// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorilla Shaman {R}
//! Creature — Ape Shaman, 1/1
//!
//! {X}{X}{1}: Destroy target noncreature artifact with mana value X.
// End of the generated card header.
// Provisional (unread e7e10b6d9997, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorillaShaman
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{X}{1}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Not(&Filter::Types(Types::CREATURE)),
                mana_value_is_x(),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
