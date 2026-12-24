// Generated from the card store by `just card header`: notes go below the end marker.
//! Entrancing Melody {X}{U}{U}
//! Sorcery
//!
//! Gain control of target creature with mana value X.
// End of the generated card header.
// Provisional (unread c413d022c6a2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EntrancingMelody
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), mana_value_is_x()]),
        ))
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();
