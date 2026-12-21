// Generated from the card store by `just card header`: notes go below the end marker.
//! Arashin Foremost {1}{W}{W}
//! Creature — Human Warrior, 2/2
//!
//! Double strike
//! Whenever this creature enters or attacks, another target Warrior creature you control gains
//! double strike until end of turn.
// End of the generated card header.
// Phase draft fae74a30ef2e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = modify(
    target(),
    &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::ArashinForemost
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Warrior),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Warrior),
                        Filter::Whose(&Players::You),
                    ]),
                )
                .other(),
            )
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
