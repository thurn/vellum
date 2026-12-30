// Generated from the card store by `just card header`: notes go below the end marker.
//! Stangg {4}{R}{G}
//! Legendary Creature — Human Warrior, 3/4
//!
//! When Stangg enters, create Stangg Twin, a legendary 3/4 red and green Human Warrior creature
//! token. Exile that token when Stangg leaves the battlefield. Sacrifice Stangg when that token
//! leaves the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Stangg
static STANGG_TWIN: CardDef = Token::StanggTwin.card();

pub static CARD: CardDef = Printed::Stangg
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &STANGG_TWIN, 1),
            delay_with(1, those()),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::LEAVES.next()).effect(&exile(carried_object())),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Leaves,
                vellum_card::Subject::Carried(Filter::Token),
            )
            .next(),
        )
        .effect(&sacrifice(this())),
    ])
    .card()
    .creating(&[&STANGG_TWIN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
