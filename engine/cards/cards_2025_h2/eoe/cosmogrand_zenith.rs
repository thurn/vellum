// Generated from the card store by `just card header`: notes go below the end marker.
//! Cosmogrand Zenith {2}{W}
//! Creature — Human Soldier, 2/4
//!
//! Whenever you cast your second spell each turn, choose one —
//! • Create two 1/1 white Human Soldier creature tokens.
//! • Put a +1/+1 counter on each creature you control.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Cosmogrand Zenith
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(&create_tokens(you(), &HUMAN_SOLDIER, 2), &[]),
    Mode::new(
        &add_counters(permanents(creature_you_control()), CounterKind::PlusOne, 1),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::CosmograndZenith
    .abilities(&[Ability::triggered(
        &Trigger::casts(you(), Filter::Any).numbered(CastNumber::ByCaster(2)),
    )
    .choosing(&MODAL)])
    .card()
    .creating(&[&HUMAN_SOLDIER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
