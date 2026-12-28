// Generated from the card store by `just card header`: notes go below the end marker.
//! Carbonize {2}{R}
//! Instant
//!
//! Carbonize deals 3 damage to any target. If it's a creature, it can't be regenerated this turn,
//! and if it would die this turn, exile it instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::Carbonize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            if_then(
                Condition::Is(Objects::Target(SpecIx::new(0)), creature()),
                &sequence(&[
                    change_rule(
                        &RuleChange {
                            players: Players::You,
                            what: Governed::Regenerate(target()),
                            when: When::Never,
                        },
                        Duration::EndOfTurn,
                    ),
                    exile_instead_if_dies_this_turn(target()),
                ]),
            ),
        ]))])
    .card();
