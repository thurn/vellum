// Generated from the card store by `just card header`: notes go below the end marker.
//! Glarecaster {4}{W}{W}
//! Creature — Bird Cleric, 3/3
//!
//! Flying
//! {5}{W}: The next time damage would be dealt to this creature and/or you this turn, that damage
//! is dealt to any target instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glarecaster
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::mana(mana("{5}{W}")))
        .target(&TargetSpec::any_target())
        .effect(&redirect_next_event_to_any_target())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // "If either you or this card would be dealt damage from multiple sources at the same time,
        // the redirection will apply to both chunks of damage."
        Scenario::new("The combat damage of two attackers is all dealt to their controller")
            .interaction(&[Card::HillGiant])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Glarecaster,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Card::HillGiant, Card::GrizzlyBears])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.activates(Card::Glarecaster, 0),
                ME.targets_player(THEM),
                THEM.attacks_with(Card::HillGiant),
                THEM.attacks_with(Card::GrizzlyBears),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.life(15),
            ]),
    ];
}
