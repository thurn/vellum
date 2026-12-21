// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonlord Silumgar {4}{U}{B}
//! Legendary Creature — Elder Dragon, 3/5
//!
//! Flying, deathtouch
//! When Dragonlord Silumgar enters, gain control of target creature or planeswalker for as long as
//! you control Dragonlord Silumgar.
// End of the generated card header.
// Phase draft f03d5a77536a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonlordSilumgar
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::WhileSource(SourceBound::YOU_CONTROL),
        ))])
    .card();
