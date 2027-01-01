// Generated from the card store by `just card header`: notes go below the end marker.
//! Wildfire Howl {1}{R}{R}
//! Sorcery
//!
//! Gift a card (You may promise an opponent a gift as you cast this spell. If you do, they draw a
//! card before its other effects.)
//! Wildfire Howl deals 2 damage to each creature. If the gift was promised, instead Wildfire Howl
//! deals 1 damage to any target and 2 damage to each creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::GIFT_A_CARD;

static PROMISED: [(Recipients, Amount); 2] = [
    (
        Recipients::Both(nth_target_player(0), target()),
        Amount::Fixed(1),
    ),
    (
        Recipients::Permanents(permanents(creature())),
        Amount::Fixed(2),
    ),
];

pub static CARD: CardDef = Printed::WildfireHowl
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().if_paid(CastingKind::Gift))
        .effect(&sequence(&[
            Effect::gift_promised(&GIFT_A_CARD),
            if_else(
                Condition::Paid(CastingKind::Gift),
                &Effect::Damage(DamageInstruction::DealDamageSplit {
                    from: this(),
                    parts: &PROMISED,
                }),
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(creature())),
                    amount: Amount::Fixed(2),
                },
            ),
        ]))])
    .casting(&[CastingOption::Gift])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
