// Generated from the card store by `just card header`: notes go below the end marker.
//! The Wasp, Winsome Avenger {1}{U}
//! Legendary Creature — Human Hero, 2/1
//!
//! Flash
//! Flying
//! When The Wasp enters, target Hero gains hexproof until end of turn.
//! Whenever The Wasp attacks, tap target creature defending player controls.
// End of the generated card header.
// Provisional (unread 9a76ae9713a7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWaspWinsomeAvenger
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Hero),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::HEXPROOF)],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&Effect::Tap(target())),
    ])
    .card();
