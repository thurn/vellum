// Generated from the card store by `just card header`: notes go below the end marker.
//! Spider-Man, Hometown Hero {4}{R}
//! Legendary Creature — Spider Human Hero, 5/4
//!
//! Reach (This creature can block creatures with flying.)
//! When Spider-Man enters, target creature with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Provisional (unread c85cf8710b28, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpiderManHometownHero
    .keywords(Keywords::REACH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
