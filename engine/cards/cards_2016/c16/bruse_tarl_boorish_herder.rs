// Generated from the card store by `just card header`: notes go below the end marker.
//! Bruse Tarl, Boorish Herder {2}{R}{W}
//! Legendary Creature — Human Ally, 3/3
//!
//! Whenever Bruse Tarl enters or attacks, target creature you control gains double strike and
//! lifelink until end of turn.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Phase draft aa776762bdb6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = modify(
    target(),
    &[Modification::AddKeywords(
        Keywords::DOUBLE_STRIKE.union(Keywords::LIFELINK),
    )],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::BruseTarlBoorishHerder
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
