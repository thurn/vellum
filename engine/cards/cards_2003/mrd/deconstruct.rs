// Generated from the card store by `just card header`: notes go below the end marker.
//! Deconstruct {2}{G}
//! Sorcery
//!
//! Destroy target artifact. Add {G}{G}{G}.
// End of the generated card header.
// Provisional (unread f73610b8bb2b, rulings, ui): `just set debt` says what is left to settle.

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
