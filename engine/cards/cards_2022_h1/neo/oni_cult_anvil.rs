// Generated from the card store by `just card header`: notes go below the end marker.
//! Oni-Cult Anvil {B}{R}
//! Artifact
//!
//! Whenever one or more artifacts you control leave the battlefield during your turn, create a 1/1
//! colorless Construct artifact creature token. This ability triggers only once each turn.
//! {T}, Sacrifice an artifact: This artifact deals 1 damage to each opponent. You gain 1 life.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};
// Token printings as made by: Oni-Cult Anvil
static CONSTRUCT: CardDef = Token::ConstructTokenC.card();

pub static CARD: CardDef = Printed::OniCultAnvil
    .abilities(&[
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Leaves,
                Subject::A(Filter::Types(Types::ARTIFACT)),
            )
            .whose(Players::You)
            .batched(),
        )
        .triggers_while(&Condition::TurnOf(Players::You))
        .triggers_once_each_turn()
        .effect(&create_tokens(you(), &CONSTRUCT, 1)),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice(Filter::Types(Types::ARTIFACT)),
        ]))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(1),
            },
            gain_life(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop])])
    .card()
    .creating(&[&CONSTRUCT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
