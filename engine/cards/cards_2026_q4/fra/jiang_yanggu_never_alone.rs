// Generated from the card store by `just card header`: notes go below the end marker.
//! Jiang Yanggu, Never Alone {3}{G}
//! Legendary Creature — Human Druid, 2/2
//!
//! When Jiang Yanggu enters, create Mowu, a legendary 3/3 green Dog creature token.
//! At the beginning of your end step, untap all tokens you control.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Jiang Yanggu, Never Alone
static MOWU: CardDef = Token::Mowu.card();

pub static CARD: CardDef = Printed::JiangYangguNeverAlone
    .abilities(&[
        when_enters(&create_tokens(you(), &MOWU, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::Untap(
            permanents(Filter::All(&[Filter::Token, yours()])),
        )),
    ])
    .card()
    .creating(&[&MOWU]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("Jiang Yanggu untaps Mowu at your end step")
            .battlefield(P0, &[Card::JiangYangguNeverAlone])
            .permanents(P0, &[Permanent::token("Mowu").tapped()])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.tapped("Mowu", 0),
            ])];
}
