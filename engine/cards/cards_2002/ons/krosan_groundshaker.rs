// Generated from the card store by `just card header`: notes go below the end marker.
//! Krosan Groundshaker {4}{G}{G}{G}
//! Creature — Beast, 6/6
//!
//! {G}: Target Beast creature gains trample until end of turn.
// End of the generated card header.
// Provisional (unread 5f2f0a328b4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KrosanGroundshaker
    .abilities(&[Ability::activated(Cost::mana(mana("{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Beast),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::AddKeywords(Keywords::TRAMPLE)],
            Duration::EndOfTurn,
        ))])
    .card();
