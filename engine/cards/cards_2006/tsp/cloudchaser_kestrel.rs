// Generated from the card store by `just card header`: notes go below the end marker.
//! Cloudchaser Kestrel {1}{W}{W}
//! Creature — Bird, 2/2
//!
//! Flying
//! When this creature enters, destroy target enchantment.
//! {W}: Target permanent becomes white until end of turn.
// End of the generated card header.
// Phase draft 0c841f885c5a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CloudchaserKestrel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::mana(mana("{W}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&modify(
                target(),
                &[Modification::SetColors(Colors::WHITE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
