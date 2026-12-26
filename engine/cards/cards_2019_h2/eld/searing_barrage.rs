// Generated from the card store by `just card header`: notes go below the end marker.
//! Searing Barrage {4}{R}
//! Instant
//!
//! Searing Barrage deals 5 damage to target creature.
//! Adamant — If at least three red mana was spent to cast this spell, Searing Barrage deals 3
//! damage to that creature's controller.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SearingBarrage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            if_then(
                Condition::SpentMana(mana("{R}{R}{R}")),
                &deal_damage_to(controller_of(target()), 3),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Adamant")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
