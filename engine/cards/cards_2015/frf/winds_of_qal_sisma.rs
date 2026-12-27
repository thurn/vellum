// Generated from the card store by `just card header`: notes go below the end marker.
//! Winds of Qal Sisma {1}{G}
//! Instant
//!
//! Prevent all combat damage that would be dealt this turn.
//! Ferocious — If you control a creature with power 4 or greater, instead prevent all combat damage
//! that would be dealt this turn by creatures your opponents control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindsOfQalSisma
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
                power_at_least(4),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &prevent_all_combat_damage(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ])),
            PreventSide::By,
        ),
        &prevent_damage(
            Recipients::Both(Players::EachPlayer, permanents(Filter::Any)),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
    ))])
    .flavor_words(&[FlavorWord::instead_if(0, "Ferocious")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WINDS: &str = Card::WindsOfQalSisma;
    const FOUR_POWER: &str = Card::AirElemental;
    const THREE_POWER: &str = Card::HillGiant;
    const AGAIN: &str = Card::RelentlessAssault;
    const LATER: &str = Card::RagingGoblin;

    pub const SCENARIOS: &[Scenario] = &[
        // Power 3 is not ferocious: the caster's own attacker deals no damage either.
        Scenario::new("Winds of Qal Sisma prevents its caster's combat damage with power 3")
            .interaction(&[THREE_POWER])
            .battlefield(P0, &[Card::Forest, Card::Forest, THREE_POWER])
            .hand(P0, &[WINDS])
            .actions(&[
                ME.casts(WINDS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(THREE_POWER),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("Ferocious Winds of Qal Sisma lets its caster's creatures deal damage")
            .interaction(&[FOUR_POWER])
            .battlefield(P0, &[Card::Forest, Card::Forest, FOUR_POWER])
            .hand(P0, &[WINDS])
            .actions(&[
                ME.casts(WINDS),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(FOUR_POWER),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(16),
            ]),
        // The shield is made before either attack. It holds in an additional combat phase,
        // against a creature that wasn't there as it was made.
        Scenario::new("Ferocious Winds of Qal Sisma prevents opponents' damage in each combat")
            .interaction(&[FOUR_POWER, THREE_POWER, AGAIN, LATER])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Forest, Card::Forest, FOUR_POWER])
            .battlefield(
                P1,
                &[
                    THREE_POWER,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[WINDS])
            .hand(P1, &[AGAIN, LATER])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(WINDS),
                THEM.attacks_with(THREE_POWER),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(20),
                THEM.casts(LATER),
                THEM.casts(AGAIN),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(LATER),
                THEM.done_attacking(),
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(20),
            ]),
    ];
}
