// Generated from the card store by `just card header`: notes go below the end marker.
//! Seasoned Tactician {2}{W}
//! Creature — Human Advisor, 1/3
//!
//! {3}, Exile the top four cards of your library: The next time a source of your choice would deal
//! damage to you this turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeasonedTactician
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::ExileTop(4)])).effect(
            &prevent_damage(
                Recipients::Players(you()),
                Prevention::NextTime,
                Some(&Filter::Any),
                PreventSide::To,
                false,
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The source is chosen as the ability resolves, after the four cards.
        Scenario::new("Seasoned Tactician prevents the damage of the attacker chosen")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::SeasonedTactician,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .library(P0, &[Card::Island; 4])
            // Two attackers, so that the source is a real choice.
            .battlefield(P1, &[Card::HillGiant, Card::GrizzlyBears])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(Card::HillGiant),
                THEM.attacks_with(Card::GrizzlyBears),
                ME.activates(Card::SeasonedTactician, 0),
                ME.has_cards(Zone::Exile, 4),
                Resolve,
                ME.picks(Card::HillGiant),
                // The Tactician could block, and doesn't.
                ME.answers(DecisionKind::Blocker, Pick::Done),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(18),
            ]),
    ];
}
