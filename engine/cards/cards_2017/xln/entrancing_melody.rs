// Generated from the card store by `just card header`: notes go below the end marker.
//! Entrancing Melody {X}{U}{U}
//! Sorcery
//!
//! Gain control of target creature with mana value X.
// End of the generated card header.
// Phase draft c413d022c6a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
