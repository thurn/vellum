// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Front {G}
//! Enchantment
//!
//! {G}{G}: Tap target creature with flying.
// End of the generated card header.
// Phase draft 7f6071c382e0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormFront
    .abilities(&[Ability::activated(Cost::mana(mana("{G}{G}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&Effect::Tap(target()))])
    .card();
