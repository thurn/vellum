// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wondrous Wasp {1}{U}
//! Legendary Creature — Human Hero, 2/1
//!
//! Flash
//! Flying
//! Wasp's Sting — When The Wondrous Wasp enters, tap up to one target creature. It loses all
//! abilities for as long as The Wondrous Wasp remains on the battlefield.
// End of the generated card header.
// Provisional (unread 44c583d53520, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWondrousWasp
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            modify(
                target(),
                &[Modification::LoseAllAbilities],
                Duration::WhileSource(SourceBound::REMAINS),
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Wasp's Sting")])
    .card();
