// Generated from the card store by `just card header`: notes go below the end marker.
//! Plaguebearer {1}{B}
//! Creature — Zombie, 1/1
//!
//! {X}{X}{B}: Destroy target nonblack creature with mana value X.
// End of the generated card header.
// Provisional (unread 8e7e66fb3ca5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Plaguebearer
    .abilities(&[Ability::activated(Cost::mana(mana("{X}{X}{B}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Colors(Colors::BLACK)),
                mana_value_is_x(),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
