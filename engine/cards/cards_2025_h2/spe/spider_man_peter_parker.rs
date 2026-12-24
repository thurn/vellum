// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man, Peter Parker {3}{W}{W}
//! Legendary Creature — Spider Human Hero, 4/4
//!
//! Flying (This creature can't be blocked except by creatures with flying or reach.)
//! Whenever you gain life, put a +1/+1 counter on target creature you control. It gains
//! indestructible until end of turn. (Damage and effects that say "destroy" don't destroy it.)
// End of the generated card header.
// Provisional (unread fb049d888a09, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManPeterParker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
