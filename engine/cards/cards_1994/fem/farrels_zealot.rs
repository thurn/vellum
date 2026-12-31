// Generated from the card store by `just card header`: notes go below the end marker.
//! Farrel's Zealot {1}{W}{W}
//! Creature — Human, 2/2
//!
//! Whenever this creature attacks and isn't blocked, you may have it deal 3 damage to target
//! creature. If you do, this creature assigns no combat damage this turn.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FarrelsZealot
    .abilities(&[Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED)
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
            ),
            if_then(
                Condition::Did,
                &change_rule(
                    &assigns_combat_damage(Objects::This, Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
