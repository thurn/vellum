// Generated from the card store by `just card header`: notes go below the end marker.
//! Redcap Melee {R}
//! Instant
//!
//! Redcap Melee deals 4 damage to target creature or planeswalker. If a nonred permanent is dealt
//! damage this way, you sacrifice a land.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedcapMelee
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            if_then(
                Condition::Is(Objects::Those, Filter::Not(&Filter::Colors(Colors::RED))),
                &sacrifice_chosen(you(), Filter::Types(Types::LAND), 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
