// Generated from the card store by `just card header`: notes go below the end marker.
//! Response {R/W}{R/W}
//! Instant
//!
//! Response deals 5 damage to target attacking or blocking creature.
//!
//! Resurgence {3}{R}{W}
//! Sorcery
//!
//! Creatures you control gain first strike and vigilance until end of turn. After this main phase,
//! there is an additional combat phase followed by an additional main phase.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::TurnPhase;
use vellum_card::phrases::attacking_or_blocking;
pub static CARD: CardDef = card_with_shape(
    Card::ResponseResurgence,
    PrintedShape::Response,
    &[
        Printed::Response.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                attacking_or_blocking(),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            })]),
        Printed::Resurgence.abilities(&[Ability::spell().effect(&sequence(&[
            modify(
                permanents(Filter::All(&[creature(), Filter::Whose(&Players::You)])),
                &[Modification::AddKeywords(
                    Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
                )],
                Duration::EndOfTurn,
            ),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat, TurnPhase::Main],
                only: None,
            }),
        ]))]),
    ],
);
