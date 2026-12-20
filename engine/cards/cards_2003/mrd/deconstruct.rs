// Generated from the card store by `just card header`: notes go below the end marker.
//! Deconstruct {2}{G}
//! Sorcery
//!
//! Destroy target artifact. Add {G}{G}{G}.
// End of the generated card header.
// Phase draft f73610b8bb2b: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Deconstruct
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&sequence(&[
            destroy(target()),
            add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(3)),
        ]))])
    .card();
