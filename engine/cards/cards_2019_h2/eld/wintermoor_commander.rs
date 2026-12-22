// Generated from the card store by `just card header`: notes go below the end marker.
//! Wintermoor Commander {W}{B}
//! Creature — Human Knight, 2/*
//!
//! Deathtouch
//! Wintermoor Commander's toughness is equal to the number of Knights you control.
//! Whenever this creature attacks, another target Knight you control gains indestructible until end
//! of turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Phase draft 9d1b006f1e90: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WintermoorCommander
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[toughness_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Knight),
                Filter::Whose(&Players::You),
            ]))))],
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Subtype(Subtype::Knight),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            )),
    ])
    .card();
