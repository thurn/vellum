// Generated from the card store by `just card header`: notes go below the end marker.
//! The Sentry, Golden Guardian {3}{W}
//! Legendary Creature — Human Hero, 5/5
//!
//! Flying, vigilance, indestructible
//! When The Sentry enters, target opponent creates The Void, a legendary 5/5 black Horror Villain
//! creature token with flying, indestructible, and "The Void attacks each combat if able."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Sentry, Golden Guardian
use vellum_card::SpecIx;
static THE_VOID: CardDef = Token::TheVoid
    .keywords(Keywords::FLYING.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::MustAttack(Objects::This),
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::TheSentryGoldenGuardian
    .keywords(
        Keywords::FLYING
            .union(Keywords::INDESTRUCTIBLE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&create_tokens(
            Players::Target(SpecIx::new(0)),
            &THE_VOID,
            1,
        ))])
    .card()
    .creating(&[&THE_VOID]);
