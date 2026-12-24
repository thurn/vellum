// Generated from the card store by `just card header`: notes go below the end marker.
//! Sonic Shrieker {2}{R}{W}{B}
//! Creature — Dragon, 4/4
//!
//! Flying
//! When this creature enters, it deals 2 damage to any target and you gain 2 life. If a player is
//! dealt damage this way, they discard a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::SonicShrieker
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Fixed(2),
        },
        gain_life(you(), 2),
        if_then(
            Condition::DealtDamageToPlayer,
            &discard(nth_target_player(0), 1),
        ),
    ]))
    .target(&TargetSpec::any_target())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
